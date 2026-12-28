#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = ["jsonschema>=4.20"]
# ///
"""mcgrady-san — 資料驗證器：JSON Schema、外鍵、47 城拓撲與戰場地圖。

需要 jsonschema；沒裝的話改用 `uv run tools/validate_data.py`。
"""

from __future__ import annotations

import heapq
import json
import math
import sys
from collections import deque
from pathlib import Path

try:
    from jsonschema import Draft202012Validator, SchemaError, validators
    from referencing.exceptions import Unresolvable
except ImportError:
    sys.exit("ERROR: 缺少 jsonschema，請改用：uv run tools/validate_data.py")

ROOT = Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data"


# 資料檔（相對 data/，可用萬用字元）→ data/schemas/<名稱>.schema.json
SCHEMA_FOR = {
    "battle_maps/*.json": "battle_map",
    "battle_setups/*.json": "battle_setup",
    "consorts/sample_consorts.json": "consorts",
    "consorts/historical_princesses.json": "princesses",
    "events/*.json": "events",
    "officers/*.json": "officers",
    "rules/ai_personalities.json": "ai_personalities",
    "rules/constants.json": "constants",
    "rules/formations.json": "formations",
    "rules/ranks.json": "ranks",
    "rules/skills.json": "skills",
    "rules/units.json": "units",
    "scenarios/*.json": "scenarios",
    "treasures/*.json": "treasures",
    "world/cities.json": "cities",
}
# schema 裡允許出現的關鍵字；拼錯的關鍵字 JSON Schema 會直接忽略，等於沒有檢查
SCHEMA_KEYWORDS = set(Draft202012Validator.VALIDATORS) | {
    "$schema", "$id", "$defs", "$comment", "title", "description", "default", "examples", "then", "else",
}
# JSON Schema 把 1.0 當整數，Rust 的整數型別不收；這裡從嚴
StrictValidator = validators.extend(
    Draft202012Validator,
    type_checker=Draft202012Validator.TYPE_CHECKER.redefine("integer", lambda _, v: type(v) is int),
)
# 6 方向的 (id, 代碼, dq, dr)，與 rust/mcgrady-san-core/src/grid 相同
HEX_DIRECTIONS = [(0, "E", 1, 0), (1, "NE", 1, -1), (2, "NW", 0, -1), (3, "W", -1, 0), (4, "SW", -1, 1), (5, "SE", 0, 1)]


def unknown_keywords(schema, where: str = ""):
    """逐層找出 schema 裡不認得的關鍵字。"""
    if not isinstance(schema, dict):
        return
    for key, value in schema.items():
        at = f"{where}/{key}"
        if key not in SCHEMA_KEYWORDS:
            yield at
        elif key in ("properties", "patternProperties", "$defs", "dependentSchemas"):
            for name, sub in value.items():
                yield from unknown_keywords(sub, f"{at}/{name}")
        elif key in ("allOf", "anyOf", "oneOf", "prefixItems"):
            for i, sub in enumerate(value):
                yield from unknown_keywords(sub, f"{at}/{i}")
        elif key not in ("const", "enum", "default", "examples"):
            yield from unknown_keywords(value, at)


def check_schemas(parsed: dict[Path, dict], errors: list[str]) -> None:
    schemas = {p: d for p, d in parsed.items() if p.parent.name == "schemas"}
    for path, schema in schemas.items():
        try:
            Draft202012Validator.check_schema(schema)
        except SchemaError as exc:
            fail(errors, f"[schema] {path.name} 本身不合法: {exc.message[:160]}")
            continue
        if not isinstance(schema, dict) or schema.get("type") != "object":
            fail(errors, f"[schema] {path.name} 頂層沒有 type: object，等於沒有檢查")
        for at in unknown_keywords(schema):
            fail(errors, f"[schema] {path.name} 有不認得的關鍵字: {at}")
    if errors:
        return
    checked = 0
    for path, data in parsed.items():
        rel = path.relative_to(DATA_DIR)
        if path in schemas:
            continue
        # 只認 data/<類別>/<檔名>；放得更深的檔案不會被後面的檢查掃到，直接當作沒有 schema
        name = next((s for pat, s in SCHEMA_FOR.items() if len(rel.parts) == 2 and rel.match(pat)), None)
        schema = parsed.get(DATA_DIR / "schemas" / f"{name}.schema.json")
        if schema is None:
            fail(errors, f"[schema] {rel} 沒有對應的 schema")
            continue
        try:
            for err in StrictValidator(schema).iter_errors(data):
                where = "/".join(map(str, err.absolute_path)) or "(root)"
                msg = err.message if len(err.message) <= 160 else f"{err.message[:80]} … {err.message[-80:]}"
                fail(errors, f"[schema] {rel} {where}: {msg}")
        except (Unresolvable, RecursionError) as exc:
            fail(errors, f"[schema] {name}.schema.json 的 $ref 無法解析: {type(exc).__name__}")
        checked += 1
    print(f"[INFO] {len(schemas)} 份 schema，套用到 {checked} 檔")


def hex_neighbors(x: int, y: int, w: int, h: int):
    """Pointy-Top Odd-R 的 6 個鄰格。"""
    o = y & 1
    for nx, ny in ((x + 1, y), (x - 1, y), (x + o, y - 1), (x + o - 1, y - 1), (x + o, y + 1), (x + o - 1, y + 1)):
        if 0 <= nx < w and 0 <= ny < h:
            yield nx, ny


def march_cost(terrain: list[list[str]], move_cost: dict, ftype: str, starts, goal, sealed=frozenset()) -> float:
    """部署區任一格到 goal 的最低移動成本；走不到回傳 inf。"""
    best = {tuple(s): 0 for s in starts}
    queue = [(0, s) for s in best]
    while queue:
        dist, pos = heapq.heappop(queue)
        if pos == goal:
            return dist
        if dist > best[pos]:
            continue
        for nxt in hex_neighbors(*pos, len(terrain[0]), len(terrain)):
            if nxt in sealed:
                continue
            nd = dist + move_cost[terrain[nxt[1]][nxt[0]]][ftype]
            if nd < best.get(nxt, math.inf):
                best[nxt] = nd
                heapq.heappush(queue, (nd, nxt))
    return math.inf


def check_battle_map(name: str, bm: dict, fdata: dict, errors: list[str]) -> None:
    w, h, rows, legend = bm["width"], bm["height"], bm["rows"], bm["legend"]
    if len(rows) != h or any(len(r) != w for r in rows) or set("".join(rows)) - set(legend):
        return  # 形狀或字元錯誤已由呼叫端回報
    move_cost = fdata["terrain_move_cost"]
    if set(legend.values()) - set(move_cost):
        fail(errors, f"[battle_map] {name} 地形不在 formations.terrain_move_cost: {sorted(set(legend.values()) - set(move_cost))}")
        return
    terrain = [[legend[c] for c in r] for r in rows]
    expected = {"main_castle": "castle", "pass": "pass", "gate": "pass"}
    castles, gates = [], set()
    for s in bm["structures"]:
        x, y = s["x"], s["y"]
        if not (0 <= x < w and 0 <= y < h):
            continue
        want = expected.get(s["type"])
        if want and terrain[y][x] != want:
            fail(errors, f"[battle_map] {name} {s['type']} ({x},{y}) 地形應為 {want}，實際為 {terrain[y][x]}")
        if s["type"] == "main_castle":
            castles.append((x, y))
        elif want:
            gates.add((x, y))
    zones = bm["deploy_zones"]
    cells = [tuple(c) for side in ("attacker", "defender") for c in zones[side]]
    off = [c for c in cells if c[0] >= w or c[1] >= h]
    if off:
        fail(errors, f"[battle_map] {name} 部署格越界: {off}")
    if len(set(cells)) != len(cells):
        fail(errors, f"[battle_map] {name} 部署格重複")
    if len(castles) != 1:
        fail(errors, f"[battle_map] {name} main_castle 必須剛好 1 座，實際為 {len(castles)}")
    if off or len(castles) != 1:
        return
    for f in fdata["formations"]:
        ftype = f["terrain_type"]
        cost = march_cost(terrain, move_cost, ftype, zones["attacker"], castles[0])
        if cost <= f["mobility"]:
            fail(errors, f"[battle_map] {name} {f['name_zh']} 第 1 日就能到主城（成本 {cost} <= 機動 {f['mobility']}）")
        if gates and ftype == "plain":  # 山岳／混合陣型本來就能翻山，不要求
            detour = march_cost(terrain, move_cost, ftype, zones["attacker"], castles[0], gates)
            if detour < cost * 1.5:
                fail(errors, f"[battle_map] {name} 關隘沒有作用：{f['name_zh']} 繞行 {detour} < 走關 {cost} × 1.5")


def max_troops(officer: dict, ranks: list[dict], battle: dict) -> int:
    """勇名可任的最高官爵的帶兵上限，沒有官爵可任用未封官上限，再與單隊上限取小。

    1a 的編制不套用君主與軍師直享 20,000 的例外（行動 A6）。
    """
    caps = [r["max_troops"] for r in ranks if r["required_valor"] <= officer["valor"]]
    return min(max(caps, default=battle["default_unranked_max_troops"]), battle["max_troops_per_unit"])


def check_battle_setup(name: str, setup: dict, maps: dict, officers: dict, ranks: list[dict], battle: dict, errors: list[str]) -> None:
    bmap = maps.get(setup["map_id"])
    if bmap is None:
        fail(errors, f"[battle_setup] {name} 引用不存在地圖: {setup['map_id']}")
        return
    seen: set[str] = set()
    for side, limit in (("attacker", battle["max_attack_units"]), ("defender", battle["max_defend_units"])):
        units = setup[side]["units"]
        if len(units) > limit:
            fail(errors, f"[battle_setup] {name} {side} 有 {len(units)} 隊，上限 {limit}")
        commanders = sum(u["is_commander"] for u in units)
        if commanders != 1:
            fail(errors, f"[battle_setup] {name} {side} 總大將必須剛好 1 位，實際為 {commanders}")
        cells = [tuple(u["cell"]) for u in units]
        if len(set(cells)) != len(cells):
            fail(errors, f"[battle_setup] {name} {side} 部署格重複")
        zone = {tuple(c) for c in bmap["deploy_zones"][side]}
        for u, cell in zip(units, cells):
            oid = u["officer_id"]
            if cell not in zone:
                fail(errors, f"[battle_setup] {name} {oid} 的 {cell} 不在 {side} 部署區")
            if oid in seen:
                fail(errors, f"[battle_setup] {name} 武將重複上場: {oid}")
            seen.add(oid)
            officer = officers.get(oid)
            if officer is None:
                fail(errors, f"[battle_setup] {name} 引用不存在武將: {oid}")
                continue
            if u["formation"] not in officer["formations"]:
                fail(errors, f"[battle_setup] {name} {oid} 不會陣型 {u['formation']}")
            cap = max_troops(officer, ranks, battle)
            if u["troops"] > cap:
                fail(errors, f"[battle_setup] {name} {oid} 兵力 {u['troops']} 超過帶兵上限 {cap}")


def no_duplicate_keys(pairs: list[tuple]) -> dict:
    """json 遇到重複的鍵會默默留下最後一個，這裡改成報錯。"""
    data = dict(pairs)
    if len(data) != len(pairs):
        keys = [k for k, _ in pairs]
        raise ValueError(f"重複的鍵: {sorted({k for k in keys if keys.count(k) > 1})}")
    return data


def no_nan(name: str):
    raise ValueError(f"不可使用 {name}")


def load_json(path: Path) -> dict:
    with path.open("r", encoding="utf-8") as f:
        return json.load(f, object_pairs_hook=no_duplicate_keys, parse_constant=no_nan)


def has_key(data: dict, dotted: str) -> bool:
    for part in dotted.split("."):
        if not isinstance(data, dict) or part not in data:
            return False
        data = data[part]
    return True


def check_constants(data: dict, errors: list[str]) -> None:
    """schema 表達不了的部分：方向向量與各種總和。"""
    battle = data["battle"]
    if [(d["id"], d["code"], d["dq"], d["dr"]) for d in battle["directions"]] != HEX_DIRECTIONS:
        fail(errors, "[constants] battle.directions 的順序或向量不對")
    if battle["damage"]["random_permille_min"] > battle["damage"]["random_permille_max"]:
        fail(errors, "[constants] battle.damage 的亂數下限大於上限")
    for today, row in battle["weather"]["transition_percent"].items():
        if sum(row.values()) != 100:
            fail(errors, f"[constants] battle.weather.transition_percent.{today} 總和是 {sum(row.values())}，應為 100")
    wind = battle["weather"]["wind_change_percent"]
    if sum(wind.values()) != 100:
        fail(errors, f"[constants] battle.weather.wind_change_percent 總和是 {sum(wind.values())}，應為 100")
    for key in battle["provisional_keys"]:
        if not has_key(data, key):
            fail(errors, f"[constants] provisional_keys 的 {key} 不存在")
    weights = data["dynasty_harem"]["inheritance_weights"]
    if sum(weights.values()) > 1:
        fail(errors, f"[constants] dynasty_harem.inheritance_weights 總和 {sum(weights.values()):.2f} 超過 1")


def names(files: dict[Path, dict]) -> str:
    return "、".join(p.name for p in files)


def fail(errors: list[str], msg: str) -> None:
    errors.append(msg)


def main() -> int:
    errors: list[str] = []

    # 1. 驗證所有 data/**/*.json 皆為合法 JSON
    json_files = sorted(DATA_DIR.rglob("*.json"))
    if not json_files:
        print("ERROR: 找不到任何 JSON 檔案", file=sys.stderr)
        return 1

    parsed: dict[Path, dict] = {}
    by_dir = lambda name: {p: d for p, d in parsed.items() if p.parent.name == name}
    for path in json_files:
        try:
            parsed[path] = load_json(path)
        except Exception as exc:
            fail(errors, f"[JSON] 解析失敗 {path.relative_to(ROOT)}: {exc}")

    print(f"[INFO] 合法 JSON 掃描：{len(parsed)}/{len(json_files)} 檔")
    check_schemas(parsed, errors)
    if errors:  # 結構不對就不往下做，避免後面的檢查讀到缺欄位的資料
        return report(errors)

    # 1.5 驗證 constants.json 的方向向量與機率總和
    const_path = DATA_DIR / "rules" / "constants.json"
    if const_path in parsed:
        check_constants(parsed[const_path], errors)
        print("[OK] constants.json：方向向量、天候與風向機率、遺傳權重檢查完成")
    else:
        fail(errors, "[constants] 缺少 data/rules/constants.json")

    # 2. 驗證 formations.json（12 種陣型，grid_index 0..11）
    formations_path = DATA_DIR / "rules" / "formations.json"
    formation_ids: set[str] = set()
    if formations_path in parsed:
        data = parsed[formations_path]
        items = data.get("formations", [])
        if len(items) != 12:
            fail(errors, f"[formations] 數量必須為 12，實際為 {len(items)}")
        indices = set()
        for item in items:
            fid = item.get("id")
            idx = item.get("grid_index")
            if not fid or fid in formation_ids:
                fail(errors, f"[formations] 重複或空白 id: {fid}")
            formation_ids.add(fid)
            indices.add(idx)
        if indices != set(range(12)):
            fail(errors, f"[formations] grid_index 必須剛好為 0..11，實際為 {sorted(indices)}")
        if const_path in parsed:
            battle = parsed[const_path]["battle"]
            shortest = min(f["range"] for f in items)
            if battle["archery"]["min_range"] > shortest:
                fail(errors, f"[formations] 有陣型射程 {shortest}，小於 archery.min_range {battle['archery']['min_range']}，永遠射不到")
            most = battle["wounded"]["base_percent"] + max(round(f["flags"]["wounded_ratio_bonus"] * 100) for f in items)
            if most > 100:
                fail(errors, f"[formations] 傷兵比例合計 {most}% 超過 100%")
        print(f"[OK] formations.json：{len(items)} 種陣型，grid_index 0..11 完整")
    else:
        fail(errors, "[formations] 缺少 data/rules/formations.json")

    # 3. 驗證 skills.json（32 武將特技 + 4 城防絕招）
    skills_path = DATA_DIR / "rules" / "skills.json"
    officer_skill_ids: set[str] = set()
    if skills_path in parsed:
        data = parsed[skills_path]
        o_skills = data.get("officer_skills", [])
        w_skills = data.get("wall_hidden_skills", [])
        if len(o_skills) != 32:
            fail(errors, f"[skills] officer_skills 必須為 32，實際為 {len(o_skills)}")
        if len(w_skills) != 4:
            fail(errors, f"[skills] wall_hidden_skills 必須為 4，實際為 {len(w_skills)}")
        all_ids: set[str] = set()
        for s in o_skills:
            sid = s.get("id")
            if not sid or sid in all_ids:
                fail(errors, f"[skills] 重複或空白 skill id: {sid}")
            all_ids.add(sid)
            officer_skill_ids.add(sid)
        for s in w_skills:
            sid = s.get("id")
            if not sid or sid in all_ids:
                fail(errors, f"[skills] 重複或空白 wall skill id: {sid}")
            all_ids.add(sid)
        print(f"[OK] skills.json：{len(o_skills)} 武將特技 + {len(w_skills)} 城防絕招")
    else:
        fail(errors, "[skills] 缺少 data/rules/skills.json")

    # 4. 驗證 cities.json（47 城、雙向對稱鄰接、單一連通圖）
    cities_path = DATA_DIR / "world" / "cities.json"
    city_ids: set[str] = set()
    if cities_path in parsed:
        data = parsed[cities_path]
        cities = data.get("cities", [])
        if len(cities) != 47:
            fail(errors, f"[cities] 城池數量必須為 47，實際為 {len(cities)}")
        adj: dict[str, set[str]] = {}
        indices: set[int] = set()
        for c in cities:
            cid = c.get("id")
            idx = c.get("index")
            if not cid or cid in city_ids:
                fail(errors, f"[cities] 重複或空白 id: {cid}")
            city_ids.add(cid)
            indices.add(idx)
            adj[cid] = set(c.get("neighbors", []))
            if cid in adj[cid]:
                fail(errors, f"[cities] 城池不可自我相鄰: {cid}")
        if indices != set(range(1, 48)):
            fail(errors, f"[cities] index 必須剛好為 1..47，缺漏/多餘: {sorted(indices ^ set(range(1, 48)))}")
        for cid, nbs in adj.items():
            for nb in nbs:
                if nb not in city_ids:
                    fail(errors, f"[cities] {cid} 引用不存在鄰城: {nb}")
                elif cid not in adj[nb]:
                    fail(errors, f"[cities] 非雙向對稱鄰接: {cid} -> {nb}（缺少 {nb} -> {cid}）")
        if city_ids:
            start = next(iter(city_ids))
            visited = {start}
            q = deque([start])
            while q:
                cur = q.popleft()
                for nb in adj.get(cur, ()):
                    if nb in city_ids and nb not in visited:
                        visited.add(nb)
                        q.append(nb)
            if len(visited) != len(city_ids):
                unreachable = sorted(city_ids - visited)
                fail(errors, f"[cities] 圖不連通，無法從 {start} 到達: {unreachable}")
        print(f"[OK] cities.json：{len(cities)} 城，雙向對稱且全圖單一連通")
    else:
        fail(errors, "[cities] 缺少 data/world/cities.json")

    # 5. 驗證 officers/*.json 的外鍵與生卒年；id 跨檔不可重複
    officers: dict[str, dict] = {}
    officer_files = by_dir("officers")
    for path, data in officer_files.items():
        for o in data["officers"]:
            oid = o["id"]
            if not oid or oid in officers:
                fail(errors, f"[officers] {path.name} 重複或空白 id: {oid}")
            officers[oid] = o
            if o["home_city"] not in city_ids:
                fail(errors, f"[officers] {path.name} {oid} 的 home_city 不存在: {o['home_city']}")
            if o["birth_year"] >= o["death_year"]:
                fail(errors, f"[officers] {path.name} {oid} 生年 {o['birth_year']} 不早於卒年 {o['death_year']}")
            for fid in o["formations"]:
                if fid not in formation_ids:
                    fail(errors, f"[officers] {path.name} {oid} 引用不存在陣型: {fid}")
            for entry in o["skill_tree"]:
                if entry["skill_id"] not in officer_skill_ids:
                    fail(errors, f"[officers] {path.name} {oid} 引用不存在特技: {entry['skill_id']}")
    officer_ids = set(officers)
    if officer_files:
        print(f"[OK] 武將：{names(officer_files)}，共 {len(officers)} 位，id 與外鍵檢查完成")
    else:
        fail(errors, "[officers] data/officers/ 沒有任何檔案")

    # 6. 驗證 battle_maps/*.json
    maps: dict[str, dict] = {}
    map_files = by_dir("battle_maps")
    for path, bm in map_files.items():
        if not bm["id"] or bm["id"] in maps:
            fail(errors, f"[battle_map] {path.name} 重複或空白 id: {bm['id']}")
        maps[bm["id"]] = bm
        w, h, rows = bm["width"], bm["height"], bm["rows"]
        if len(rows) != h:
            fail(errors, f"[battle_map] {path.name} rows 行數 {len(rows)} != height {h}")
        for r_idx, row in enumerate(rows):
            if len(row) != w:
                fail(errors, f"[battle_map] {path.name} 第 {r_idx} 行長度 {len(row)} != width {w}")
            bad_chars = set(row) - set(bm["legend"])
            if bad_chars:
                fail(errors, f"[battle_map] {path.name} 第 {r_idx} 行含未定義地形字元: {bad_chars}")
        for side in ("attacker", "defender"):
            if not any(s["type"] == "granary" and s.get("side") == side for s in bm["structures"]):
                fail(errors, f"[battle_map] {path.name} {side} 沒有糧庫")
        spots = [(s["x"], s["y"]) for s in bm["structures"]]
        if len(set(spots)) != len(spots):
            fail(errors, f"[battle_map] {path.name} 有設施在同一格")
        for s in bm["structures"]:
            if not (0 <= s["x"] < w and 0 <= s["y"] < h):
                fail(errors, f"[battle_map] {path.name} 設施越界: {s}")
        if formations_path in parsed:
            check_battle_map(path.name, bm, parsed[formations_path], errors)
    if map_files:
        print(f"[OK] 戰場圖：{names(map_files)}，形狀、設施、部署格與關隘檢查完成")
    else:
        fail(errors, "[battle_map] data/battle_maps/ 沒有任何檔案")

    # 7. 驗證 scenarios/*.json
    scenario_ids: set[str] = set()
    scenario_files = by_dir("scenarios")
    for path, scen in scenario_files.items():
        if not scen["id"] or scen["id"] in scenario_ids:
            fail(errors, f"[scenario] {path.name} 重複或空白 id: {scen['id']}")
        scenario_ids.add(scen["id"])
        for fac in scen["factions"]:
            if fac["ruler_id"] not in officer_ids:
                fail(errors, f"[scenario] {path.name} 勢力 {fac['id']} ruler_id 不存在: {fac['ruler_id']}")
            for cid in fac["cities"]:
                if cid not in city_ids:
                    fail(errors, f"[scenario] {path.name} 勢力 {fac['id']} 引用不存在城池: {cid}")
            for oid in fac["officers"]:
                if oid not in officer_ids:
                    fail(errors, f"[scenario] {path.name} 勢力 {fac['id']} 引用不存在武將: {oid}")
    if scenario_files:
        print(f"[OK] 劇本：{names(scenario_files)}，勢力引用檢查完成")
    else:
        fail(errors, "[scenario] data/scenarios/ 沒有任何檔案")

    # 8. 驗證 consorts/sample_consorts.json（後宮妃嬪外鍵與五圍範圍）
    consorts_path = DATA_DIR / "consorts" / "sample_consorts.json"
    if consorts_path in parsed:
        consorts = parsed[consorts_path].get("consorts", [])
        consort_ids: set[str] = set()
        for cs in consorts:
            csid = cs.get("id")
            if not csid or csid in consort_ids:
                fail(errors, f"[consorts] 重複或空白 id: {csid}")
            consort_ids.add(csid)
            hc = cs.get("home_city")
            if hc not in city_ids:
                fail(errors, f"[consorts] {csid} 的 home_city 不存在: {hc}")
            ir = cs.get("initial_ruler_id")
            if ir is not None and ir not in officer_ids:
                fail(errors, f"[consorts] {csid} 的 initial_ruler_id 不存在: {ir}")
            stats = cs.get("stats", {})
            for k in ("lea", "war", "int", "pol", "cha"):
                v = stats.get(k)
                if not isinstance(v, int) or not (1 <= v <= 100):
                    fail(errors, f"[consorts] {csid} stats.{k} 超出 1..100: {v}")
            for sid in cs.get("inheritable_skills", []):
                if sid not in officer_skill_ids:
                    fail(errors, f"[consorts] {csid} 引用不存在特技: {sid}")
        print(f"[OK] sample_consorts.json：{len(consorts)} 位名媛外鍵與五圍驗證通過")
    else:
        fail(errors, "[consorts] 缺少 data/consorts/sample_consorts.json")

    # 9. 驗證 consorts/historical_princesses.json（諸侯公主考據與二創角色名禁詞檢核）
    princesses_path = DATA_DIR / "consorts" / "historical_princesses.json"
    banned_modern_names = ("呂玲綺",)
    valid_tiers = {"A_named", "A_unnamed", "B", "C_public"}
    if princesses_path in parsed:
        princesses = parsed[princesses_path].get("princesses", [])
        if len(princesses) < 20:
            fail(errors, f"[princesses] 數量應 >= 20，實際為 {len(princesses)}")
        p_ids: set[str] = set()
        for p in princesses:
            pid = p.get("id")
            if not pid or pid in p_ids:
                fail(errors, f"[princesses] 重複或空白 id: {pid}")
            p_ids.add(pid)
            name_zh = p.get("name_zh", "")
            title_zh = p.get("historical_title_zh", "")
            for bad in banned_modern_names:
                if bad in name_zh or bad in title_zh:
                    fail(errors, f"[princesses] 二創角色名禁詞 '{bad}' 出現於 {pid}")
            tier = p.get("historical_tier")
            if tier not in valid_tiers:
                fail(errors, f"[princesses] {pid} historical_tier 不合法: {tier}")
            hc = p.get("home_city")
            if hc not in city_ids:
                fail(errors, f"[princesses] {pid} 的 home_city 不存在: {hc}")
            stats = p.get("stats", {})
            for k in ("lea", "war", "int", "pol", "cha"):
                v = stats.get(k)
                if not isinstance(v, int) or not (1 <= v <= 100):
                    fail(errors, f"[princesses] {pid} stats.{k} 超出 1..100: {v}")
            for sid in p.get("inheritable_skills", []):
                if sid not in officer_skill_ids:
                    fail(errors, f"[princesses] {pid} 引用不存在特技: {sid}")
        print(f"[OK] historical_princesses.json：{len(princesses)} 位諸侯公主/郡主外鍵與禁詞驗證通過")
    else:
        fail(errors, "[princesses] 缺少 data/consorts/historical_princesses.json")

    # 10. 驗證 rules/units.json（4 基礎兵科 + 12 地域精銳兵種）
    units_path = DATA_DIR / "rules" / "units.json"
    if units_path in parsed:
        udata = parsed[units_path]
        base_units = udata.get("base_units", [])
        elite_units = udata.get("elite_units", [])
        base_ids = {u.get("id") for u in base_units}
        if len(base_units) != 4 or base_ids != {"infantry", "cavalry", "archer", "navy"}:
            fail(errors, f"[units] base_units 必須剛好為 infantry/cavalry/archer/navy，實際為 {sorted(base_ids)}")
        if len(elite_units) != 12:
            fail(errors, f"[units] elite_units 數量應為 12，實際為 {len(elite_units)}")
        seen_ids = set(base_ids)
        for eu in elite_units:
            eid = eu.get("id")
            if not eid or eid in seen_ids:
                fail(errors, f"[units] 重複或空白 id: {eid}")
            seen_ids.add(eid)
            if eu.get("base_class") not in base_ids:
                fail(errors, f"[units] {eid} base_class 不合法: {eu.get('base_class')}")
            if eu.get("historical_tier") not in {"A", "B", "C_public"}:
                fail(errors, f"[units] {eid} historical_tier 不合法: {eu.get('historical_tier')}")
            if not eu.get("mode_availability"):
                fail(errors, f"[units] {eid} mode_availability 不可為空")
            for cid in eu.get("unlock_cities", []):
                if cid not in city_ids:
                    fail(errors, f"[units] {eid} 引用不存在 unlock_city: {cid}")
        print(f"[OK] units.json：{len(base_units)} 基礎兵科 + {len(elite_units)} 地域精銳兵種外鍵驗證通過")
    else:
        fail(errors, "[units] 缺少 data/rules/units.json")

    # 11. 驗證 rules/ai_personalities.json（4 難度 + 君主人格權重）
    ai_path = DATA_DIR / "rules" / "ai_personalities.json"
    required_weights = {
        "aggression", "scheme_bias", "diplomacy_trust",
        "fame_care", "duel_pride", "dynasty_focus", "elite_investment"
    }
    if ai_path in parsed:
        adata = parsed[ai_path]
        diffs = adata.get("difficulty_profiles", {})
        if set(diffs.keys()) != {"easy", "normal", "hard", "super_pk"}:
            fail(errors, f"[ai] difficulty_profiles 必須剛好含 easy/normal/hard/super_pk，實際為 {sorted(diffs.keys())}")
        pers = adata.get("personalities", [])
        if len(pers) < 6:
            fail(errors, f"[ai] personalities 數量應 >= 6，實際為 {len(pers)}")
        seen_ai: set[str] = set()
        for p in pers:
            aid = p.get("id")
            if not aid or aid in seen_ai:
                fail(errors, f"[ai] 重複或空白 personality id: {aid}")
            seen_ai.add(aid)
            weights = p.get("weights", {})
            for wk in required_weights:
                wv = weights.get(wk)
                if not isinstance(wv, (int, float)) or not (0.0 <= wv <= 1.0):
                    fail(errors, f"[ai] {aid} weights.{wk} 超出 0..1: {wv}")
        print(f"[OK] ai_personalities.json：{len(diffs)} 難度 + {len(pers)} 組君主人格權重驗證通過")
    else:
        fail(errors, "[ai] 缺少 data/rules/ai_personalities.json")

    # 12. 驗證 rules/ranks.json（名聲區間連續、官爵單調遞增）
    ranks = parsed[DATA_DIR / "rules" / "ranks.json"] if DATA_DIR / "rules" / "ranks.json" in parsed else None
    if ranks:
        expected_min = 0
        for band in ranks["fame_commands"]:
            if band["min_fame"] != expected_min or band["max_fame"] < band["min_fame"]:
                fail(errors, f"[ranks] fame_commands 區間不連續: {band}（應從 {expected_min} 開始）")
            expected_min = band["max_fame"] + 1
        if expected_min != 1001:
            fail(errors, f"[ranks] fame_commands 未剛好覆蓋 0..1000，止於 {expected_min - 1}")
        general = ranks["general_ranks"]
        if len({g["id"] for g in general}) != len(general):
            fail(errors, "[ranks] general_ranks 有重複 id")
        for lo, hi in zip(general, general[1:]):
            if hi["required_valor"] < lo["required_valor"] or hi["max_troops"] < lo["max_troops"]:
                fail(errors, f"[ranks] 官爵順序倒退: {lo['id']} -> {hi['id']}")
        print(f"[OK] ranks.json：{len(ranks['fame_commands'])} 段名聲區間連續、{len(general)} 個將軍號單調遞增")
    else:
        fail(errors, "[ranks] 缺少 data/rules/ranks.json")

    # 13. 驗證 treasures 與 events 的 id 與外鍵
    for path, data in parsed.items():
        kind = path.parent.name
        if kind not in ("treasures", "events"):
            continue
        ids = [i["id"] for i in data[kind]]
        if len(set(ids)) != len(ids) or not ids:
            fail(errors, f"[{kind}] {path.name} id 重複或清單為空")
        if kind == "events":
            for ev in data["events"]:
                cond = ev["conditions"]
                people = cond.get("required_officers_same_city", []) + cond.get("required_rulers", [])
                for eff in ev["effects"]:
                    people += eff.get("targets", []) + ([eff["target_ruler"]] if "target_ruler" in eff else [])
                for oid in sorted(set(people) - officer_ids):
                    fail(errors, f"[events] {ev['id']} 引用不存在武將: {oid}")
                if "city_id" in cond and cond["city_id"] not in city_ids:
                    fail(errors, f"[events] {ev['id']} 引用不存在城池: {cond['city_id']}")
        print(f"[OK] {path.name}：{len(ids)} 筆 id 與外鍵檢查完成")

    # 14. 驗證 battle_setups/*.json（編制）
    if errors:  # 編制引用武將、官爵與地圖，那些有錯就先不查
        return report(errors)
    setups = by_dir("battle_setups")
    if not setups:
        fail(errors, "[battle_setup] data/battle_setups/ 沒有任何檔案")
    setup_ids: set[str] = set()
    for path, setup in setups.items():
        if setup["id"] in setup_ids:
            fail(errors, f"[battle_setup] {path.name} 重複 id: {setup['id']}")
        setup_ids.add(setup["id"])
        check_battle_setup(path.name, setup, maps, officers, ranks["general_ranks"], parsed[const_path]["battle"], errors)
    if not errors:
        print(f"[OK] 編制：{names(setups)}，武將、陣型、兵力上限、部署格與總大將檢查完成")

    return report(errors)


def report(errors: list[str]) -> int:
    if errors:
        print("\n[FAILED] 發現以下資料錯誤：", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print("\n[PASS] 所有資料結構、外鍵與 47 城連通性檢查全數通過！")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
