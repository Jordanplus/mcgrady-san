#!/usr/bin/env python3
"""validate_data.py 的反向測試：逐一弄壞資料副本，確認驗證器會因正確的理由變紅。

只在暫存目錄操作，不碰 repo 內的 data/。
"""

import json
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONST = "rules/constants.json"
MAP = "battle_maps/hulao_luoyang_mvp.json"
FORM, RANKS, UNITS = "rules/formations.json", "rules/ranks.json", "rules/units.json"
CONS, PRIN = "consorts/sample_consorts.json", "consorts/historical_princesses.json"
SETUP = "battle_setups/hulao_mvp.json"
OFF, SCEN = "officers/sample_officers.json", "scenarios/01_yellow_turbans.json"
EV, TR = "events/sample_events.json", "treasures/sample_treasures.json"


def flatten_ridge(d):
    d["rows"][4] = "." * d["width"]


def close_castle(d):
    d["deploy_zones"]["attacker"][0] = [3, 7]


def original(rel):
    return json.loads((ROOT / "data" / rel).read_text(encoding="utf-8"))


def second(rel, change=lambda d: None, **fields):
    """做出同類的第二個檔案：複製 rel，改掉 fields，再弄壞一處。"""
    def fill(d):
        d.update(original(rel), **fields)
        change(d)
    return fill


def second_officers(**fields):
    def fill(d):
        d.update(schema_version=1, officers=[{**original(OFF)["officers"][0], "id": "extra", **fields}])
    return fill


def drop_castle(d):
    d["structures"] = [s for s in d["structures"] if s["type"] != "main_castle"]


def unit(d, i=0, side="attacker"):
    return d[side]["units"][i]


# (說明, 檔案, 破壞方式：函式或 (原文, 改成), 錯誤訊息必須包含的字串)
CASES = [
    ("陣型攻擊力改成字串", FORM, lambda d: d["formations"][0].update(atk="abc"), "[schema] rules/formations.json formations/0/atk"),
    ("移除移動成本表", FORM, lambda d: d.pop("terrain_move_cost"), "'terrain_move_cost' is a required property"),
    ("移動成本缺一種地形", FORM, lambda d: d["terrain_move_cost"].pop("road"), "terrain_move_cost: 'road' is a required property"),
    ("移動成本為 0", FORM, lambda d: d["terrain_move_cost"]["road"].update(plain=0), "terrain_move_cost/road/plain: 0 is less than the minimum of 1"),
    ("ranks.json 清空", RANKS, lambda d: d.clear(), "[schema] rules/ranks.json"),
    ("名聲區間有缺口", RANKS, lambda d: d["fame_commands"].pop(2), "區間不連續"),
    ("名聲區間沒到 1000", RANKS, lambda d: d["fame_commands"].pop(), "未剛好覆蓋 0..1000"),
    ("官爵帶兵上限倒退", RANKS, lambda d: d["general_ranks"][-1].update(max_troops=5000), "官爵順序倒退"),
    ("寶物檔清空", TR, lambda d: d.clear(), "[schema] treasures/"),
    ("寶物 id 重複", TR, lambda d: d["treasures"].append(d["treasures"][0]), "[treasures]"),
    ("事件檔清空", EV, lambda d: d.clear(), "[schema] events/"),
    ("事件引用不存在武將", EV, lambda d: d["events"][0]["effects"][0]["targets"].append("nobody"), "引用不存在武將: nobody"),
    ("事件引用不存在城池", EV, lambda d: d["events"][0]["conditions"].update(city_id="nowhere"), "引用不存在城池: nowhere"),
    ("移除兵科相剋矩陣", UNITS, lambda d: d.pop("class_matchup_matrix"), "'class_matchup_matrix' is a required property"),
    ("相剋矩陣缺一格", UNITS, lambda d: d["class_matchup_matrix"]["navy"].pop("archer"), "class_matchup_matrix/navy: 'archer' is a required property"),
    ("武將生年晚於卒年", OFF, lambda d: d["officers"][0].update(birth_year=300), "不早於卒年"),
    ("武將出身城不存在", OFF, lambda d: d["officers"][0].update(home_city="nowhere"), "home_city 不存在"),
    ("武將缺統帥", OFF, lambda d: d["officers"][0]["stats"].pop("lea"), "officers/0/stats: 'lea' is a required property"),
    ("名媛缺統帥", CONS, lambda d: d["consorts"][0]["stats"].pop("lea"), "consorts/0/stats: 'lea' is a required property"),
    ("公主缺統帥", PRIN, lambda d: d["princesses"][0]["stats"].pop("lea"), "princesses/0/stats: 'lea' is a required property"),
    ("城池鄰接不對稱", "world/cities.json", lambda d: next(c for c in d["cities"] if len(c["neighbors"]) > 1)["neighbors"].pop(), "非雙向對稱鄰接"),
    ("部署格越界", MAP, lambda d: d["deploy_zones"]["attacker"].append([99, 99]), "部署格越界"),
    ("部署格重複", MAP, lambda d: d["deploy_zones"]["attacker"].append([17, 5]), "部署格重複"),
    ("主城不在城池地形上", MAP, lambda d: d["structures"][0].update(x=3), "main_castle (3,7) 地形應為 castle"),
    ("山脊開洞，關隘失效", MAP, flatten_ridge, "關隘沒有作用"),
    ("攻方貼著主城部署", MAP, close_castle, "第 1 日就能到主城"),
    ("編制：地圖不存在", SETUP, lambda d: d.update(map_id="nowhere"), "引用不存在地圖: nowhere"),
    ("編制：武將不存在", SETUP, lambda d: unit(d).update(officer_id="nobody"), "引用不存在武將: nobody"),
    ("編制：同一武將上場兩次", SETUP, lambda d: unit(d).update(officer_id="guan_yu", formation="yan_yue"), "武將重複上場: guan_yu"),
    ("編制：陣型不在武將清單", SETUP, lambda d: unit(d).update(formation="shui_zhen"), "zhang_fei 不會陣型 shui_zhen"),
    ("編制：兵力超過官爵上限", SETUP, lambda d: unit(d).update(troops=13001), "zhang_fei 兵力 13001 超過帶兵上限 13000"),
    ("編制：君主也不享 20,000 例外", SETUP, lambda d: unit(d, 4).update(troops=10001), "liu_bei 兵力 10001 超過帶兵上限 10000"),
    ("編制：部署到對方區域", SETUP, lambda d: unit(d).update(cell=[10, 7]), "zhang_fei 的 (10, 7) 不在 attacker 部署區"),
    ("編制：部署格重複", SETUP, lambda d: unit(d).update(cell=[18, 6]), "attacker 部署格重複"),
    ("編制：兩位總大將", SETUP, lambda d: unit(d).update(is_commander=True), "attacker 總大將必須剛好 1 位，實際為 2"),
    ("編制：沒有總大將", SETUP, lambda d: unit(d, 4, "defender").update(is_commander=False), "defender 總大將必須剛好 1 位，實際為 0"),
    ("編制：隊數超過上限", CONST, lambda d: d["battle"].update(max_defend_units=4), "defender 有 5 隊，上限 4"),
    ("編制：多一個未知欄位", SETUP, lambda d: unit(d).update(wounded=0), "'wounded' was unexpected"),
    ("第二份武將檔：出身城不存在", "officers/extra.json", second_officers(home_city="nowhere"), "extra.json extra 的 home_city 不存在"),
    ("第二份武將檔：陣型不存在", "officers/extra.json", second_officers(formations=["nope"]), "extra.json extra 引用不存在陣型: nope"),
    ("第二份武將檔：id 與第一份重複", "officers/extra.json", second_officers(id="liu_bei"), "重複或空白 id: liu_bei"),
    ("第二張地圖缺主城", "battle_maps/extra.json", second(MAP, drop_castle, id="extra"), "extra.json main_castle 必須剛好 1 座，實際為 0"),
    ("第二張地圖 id 重複", "battle_maps/extra.json", second(MAP), "重複或空白 id: hulao_luoyang_mvp"),
    ("第二份劇本君主不存在", "scenarios/02.json", second(SCEN, lambda d: d["factions"][0].update(ruler_id="nobody"), id="extra"), "02.json 勢力 han_he_jin ruler_id 不存在: nobody"),
    ("第二份劇本 id 重複", "scenarios/02.json", second(SCEN), "重複或空白 id: yellow_turbans_184"),
    ("陣型攻擊值 9999", FORM, lambda d: d["formations"][0].update(atk=9999), "formations/0/atk: 9999 is greater than"),
    ("陣型射程 99", FORM, lambda d: d["formations"][0].update(range=99), "formations/0/range: 99 is greater than"),
    ("移動成本列寫成陣列", FORM, lambda d: d["terrain_move_cost"].update(road=[1, 2, 6, 1]), "terrain_move_cost/road: [1, 2, 6, 1] is not of type 'object'"),
    ("陣型多一個未知欄位", FORM, lambda d: d["formations"][0].update(attack=1), "'attack' was unexpected"),
    ("相剋倍率 100", UNITS, lambda d: d["class_matchup_matrix"]["navy"].update(archer=100), "100 is greater than"),
    ("兵種多一個未知欄位", UNITS, lambda d: d["base_units"][0].update(x=1), "'x' was unexpected"),
    ("官爵多一個未知欄位", RANKS, lambda d: d["general_ranks"][0].update(x=1), "'x' was unexpected"),
    ("武將多一個未知欄位", OFF, lambda d: d["officers"][0].update(x=1), "'x' was unexpected"),
    ("地圖多一個未知欄位", MAP, lambda d: d.update(x=1), "'x' was unexpected"),
    ("地圖用 even_r_offset", MAP, lambda d: d.update(storage_layout="even_r_offset"), "'odd_r_offset' was expected"),
    ("schema 的 required 拼錯", "schemas/formations.schema.json", lambda d: d.update(requierd=d.pop("required")), "不認得的關鍵字: /requierd"),
    ("schema 深層的 minimum 拼錯", "schemas/officers.schema.json", lambda d: d["properties"]["officers"]["items"]["properties"]["valor"].update(minimun=0), "不認得的關鍵字: /properties/officers/items/properties/valor/minimun"),
    ("schema 的 type 寫錯", "schemas/ranks.schema.json", lambda d: d.update(type="objct"), "ranks.schema.json 本身不合法"),
    ("常數：刪掉 strategic", CONST, lambda d: d.pop("strategic"), "'strategic' is a required property"),
    ("常數：背面倍率 -5", CONST, lambda d: d["battle"]["direction_damage_multiplier"].update(rear=-5), "direction_damage_multiplier/rear: -5 is less than"),
    ("常數：方向倍率寫成陣列", CONST, lambda d: d["battle"].update(direction_damage_multiplier=[1.4, 1.25, 1.15, 1.0]), "is not of type 'object'"),
    ("常數：max_days 是字串", CONST, lambda d: d["battle"].update(max_days="30"), "battle/max_days: '30' is not of type 'integer'"),
    ("常數：6 個方向向量相同", CONST, lambda d: [x.update(dq=1, dr=0) for x in d["battle"]["directions"]], "battle.directions 的順序或向量不對"),
    ("常數：刪掉三個進階區段", CONST, lambda d: [d.pop(k) for k in ("game_modes", "dynasty_harem", "pk_wall_skills")], "'game_modes' is a required property"),
    ("常數：遺傳權重總和 3.0", CONST, lambda d: d["dynasty_harem"]["inheritance_weights"].update(father=1.0, mother=1.0, capital_culture=1.0), "inheritance_weights 總和 3.00 超過 1"),
    ("常數：fog_of_war 是空物件", CONST, lambda d: d["fog_of_war"].clear(), "fog_of_war: 'enabled_by_default' is a required property"),
    ("常數：天候轉移一列總和不是 100", CONST, lambda d: d["battle"]["weather"]["transition_percent"]["rain"].update(storm=14), "transition_percent.rain 總和是 99"),
    ("常數：風向機率總和不是 100", CONST, lambda d: d["battle"]["weather"]["wind_change_percent"].update(reroll=11), "wind_change_percent 總和是 101"),
    ("常數：亂數上下限顛倒", CONST, lambda d: d["battle"]["damage"].update(random_permille_min=1081), "亂數下限大於上限"),
    ("地圖圖例重複鍵", MAP, ('"S": "swamp"', '"S": "swamp", "S": "plain"'), "重複的鍵: ['S']"),
    ("數值寫成 NaN", CONST, ('"troops_exponent": 0.55', '"troops_exponent": NaN'), "不可使用 NaN"),
    ("移動成本寫成 2.0", FORM, lambda d: d["terrain_move_cost"]["plain"].update(plain=2.0), "terrain_move_cost/plain/plain: 2.0 is not of type 'integer'"),
    ("五圍寫成 76.0", OFF, lambda d: d["officers"][0]["stats"].update(lea=76.0), "stats/lea: 76.0 is not of type 'integer'"),
    ("地圖座標寫成 1.0", MAP, lambda d: d["structures"][0].update(x=1.0), "structures/0/x: 1.0 is not of type 'integer'"),
    ("糧數超過 32 位元", SETUP, lambda d: d["attacker"].update(food=10**12), "attacker/food: 1000000000000 is greater than"),
    ("第二份編制 id 重複", "battle_setups/extra.json", second(SETUP), "重複 id: hulao_mvp"),
    ("資料檔放在更深的目錄", "mods/rules/constants.json", second(CONST), "mods/rules/constants.json 沒有對應的 schema"),
    ("schema 的 $ref 寫錯", "schemas/battle_setup.schema.json", lambda d: d["properties"]["attacker"].update({"$ref": "#/$defs/sides"}), "battle_setup.schema.json 的 $ref 無法解析"),
    ("schema 被清空", "schemas/battle_setup.schema.json", lambda d: d.clear(), "battle_setup.schema.json 頂層沒有 type: object"),
    ("官爵清空", RANKS, lambda d: d["general_ranks"].clear(), "general_ranks: [] should be non-empty"),
    ("少一個陣型", FORM, lambda d: d["formations"].pop(), "is too short"),
    ("弓矢最短距離大於射程", CONST, lambda d: d["battle"]["archery"].update(min_range=3), "小於 archery.min_range 3"),
    ("傷兵比例合計超過 100%", CONST, lambda d: d["battle"]["wounded"].update(base_percent=66), "傷兵比例合計 101%"),
    ("暫定鍵不存在", CONST, lambda d: d["battle"]["provisional_keys"].append("battle.fire.max_age_dayz"), "battle.fire.max_age_dayz 不存在"),
    ("糧庫沒寫屬於哪一方", MAP, lambda d: d["structures"][4].pop("side"), "'side' is a required property"),
    ("關口寫了所屬方", MAP, lambda d: d["structures"][3].update(side="attacker"), "structures/3: False schema does not allow 'attacker'"),
    ("兩座糧庫同一方", MAP, lambda d: d["structures"][4].update(side="attacker"), "defender 沒有糧庫"),
    ("兩個設施同一格", MAP, lambda d: d["structures"][4].update(x=10, y=13), "有設施在同一格"),
    ("新增沒有 schema 的資料檔", "rules/mystery.json", lambda d: d.update(x=1), "沒有對應的 schema"),
]


def run(case=None):
    with tempfile.TemporaryDirectory() as tmp:
        repo = Path(tmp)
        shutil.copytree(ROOT / "data", repo / "data")
        (repo / "tools").mkdir()
        shutil.copy(ROOT / "tools" / "validate_data.py", repo / "tools")
        if case:
            path = repo / "data" / case[1]
            if isinstance(case[2], tuple):  # 直接改文字：重複鍵在 dict 裡表達不出來
                text = path.read_text(encoding="utf-8")
                assert case[2][0] in text, case[0]
                path.write_text(text.replace(*case[2], 1), encoding="utf-8")
            else:
                data = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
                case[2](data)
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(json.dumps(data, ensure_ascii=False), encoding="utf-8")
        return subprocess.run([sys.executable, str(repo / "tools" / "validate_data.py")], capture_output=True, text=True)


def main() -> int:
    base = run()
    if base.returncode != 0:
        print(f"[FAILED] 基線不是綠的，反向測試沒有意義\n{base.stderr}", file=sys.stderr)
        return 1
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(run, CASES))
    missed = 0
    for (label, _, _, want), res in zip(CASES, results):
        if res.returncode == 1 and want in res.stderr and "Traceback" not in res.stderr:
            continue
        missed += 1
        print(f"  - 沒抓到：{label}（exit {res.returncode}，預期訊息「{want}」）\n{res.stderr[-400:]}", file=sys.stderr)
    print(f"[{'FAILED' if missed else 'PASS'}] 反向測試 {len(CASES)} 種壞法，抓到 {len(CASES) - missed}")
    return 1 if missed else 0


if __name__ == "__main__":
    raise SystemExit(main())
