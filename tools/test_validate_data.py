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
MAP = "battle_maps/hulao_luoyang_mvp.json"
FORM, RANKS, UNITS = "rules/formations.json", "rules/ranks.json", "rules/units.json"
CONS, PRIN = "consorts/sample_consorts.json", "consorts/historical_princesses.json"
OFF, EV, TR = "officers/sample_officers.json", "events/sample_events.json", "treasures/sample_treasures.json"


def flatten_ridge(d):
    d["rows"][4] = "." * d["width"]


def close_castle(d):
    d["deploy_zones"]["attacker"][0] = [3, 7]


# (說明, 檔案, 破壞方式, 錯誤訊息必須包含的字串)
CASES = [
    ("陣型攻擊力改成字串", FORM, lambda d: d["formations"][0].update(atk="abc"), "[schema] rules/formations.json formations/0/atk"),
    ("移除移動成本表", FORM, lambda d: d.pop("terrain_move_cost"), "'terrain_move_cost' is a required property"),
    ("移動成本缺一種地形", FORM, lambda d: d["terrain_move_cost"].pop("road"), "地形清單不一致"),
    ("移動成本為 0", FORM, lambda d: d["terrain_move_cost"]["road"].update(plain=0), "皆為正整數"),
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
    ("相剋矩陣缺一格", UNITS, lambda d: d["class_matchup_matrix"]["navy"].pop("archer"), "必須是 4×4"),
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
            data = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
            case[2](data)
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
