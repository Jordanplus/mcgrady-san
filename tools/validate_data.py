#!/usr/bin/env python3
"""mcgrady-san — 資料完整性與 47 城拓撲驗證器（僅使用標準函式庫）。"""

from __future__ import annotations

import json
import sys
from collections import deque
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data"


def load_json(path: Path) -> dict:
    with path.open("r", encoding="utf-8") as f:
        return json.load(f)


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
    for path in json_files:
        try:
            parsed[path] = load_json(path)
        except Exception as exc:
            fail(errors, f"[JSON] 解析失敗 {path.relative_to(ROOT)}: {exc}")

    print(f"[INFO] 合法 JSON 掃描：{len(parsed)}/{len(json_files)} 檔")

    # 1.5 驗證 constants.json 六邊形戰場規則與進階系統常數區段
    const_path = DATA_DIR / "rules" / "constants.json"
    if const_path in parsed:
        const_data = parsed[const_path]
        battle_cfg = const_data.get("battle", {})
        if battle_cfg.get("grid_type") != "hex_pointy_top":
            fail(errors, f"[constants] battle.grid_type 必須為 hex_pointy_top，實際為 {battle_cfg.get('grid_type')}")
        if len(battle_cfg.get("directions", [])) != 6:
            fail(errors, f"[constants] battle.directions 必須為 6 方向")
        if len(battle_cfg.get("winds", [])) != 6:
            fail(errors, f"[constants] battle.winds 必須為 6 向風向")
        required_sections = ("fog_of_war", "seasonal_tactics", "replay_and_camera", "endgame")
        missing_sections = [s for s in required_sections if not isinstance(const_data.get(s), dict)]
        if missing_sections:
            fail(errors, f"[constants] 缺少必要進階系統常數區段: {missing_sections}")
        else:
            print("[OK] constants.json：hex_pointy_top 6 方向/6 向風向與 4 大進階系統區段驗證通過")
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

    # 5. 驗證 sample_officers.json 外鍵與四圍範圍
    officers_path = DATA_DIR / "officers" / "sample_officers.json"
    officer_ids: set[str] = set()
    if officers_path in parsed:
        officers = parsed[officers_path].get("officers", [])
        for o in officers:
            oid = o.get("id")
            if not oid or oid in officer_ids:
                fail(errors, f"[officers] 重複或空白 id: {oid}")
            officer_ids.add(oid)
            hc = o.get("home_city")
            if hc not in city_ids:
                fail(errors, f"[officers] {oid} 的 home_city 不存在: {hc}")
            stats = o.get("stats", {})
            for k in ("war", "int", "pol", "cha"):
                v = stats.get(k)
                if not isinstance(v, int) or not (1 <= v <= 100):
                    fail(errors, f"[officers] {oid} stats.{k} 超出 1..100: {v}")
            for fid in o.get("formations", []):
                if fid not in formation_ids:
                    fail(errors, f"[officers] {oid} 引用不存在陣型: {fid}")
            tree = o.get("skill_tree", [])
            if len(tree) > 6:
                fail(errors, f"[officers] {oid} skill_tree 超過 6 項")
            for entry in tree:
                sid = entry.get("skill_id")
                exp = entry.get("unlock_exp")
                if sid not in officer_skill_ids:
                    fail(errors, f"[officers] {oid} 引用不存在特技: {sid}")
                if not isinstance(exp, int) or not (0 <= exp <= 60000):
                    fail(errors, f"[officers] {oid} unlock_exp 超出 0..60000: {exp}")
        print(f"[OK] sample_officers.json：{len(officers)} 位名將外鍵與四圍驗證通過")
    else:
        fail(errors, "[officers] 缺少 data/officers/sample_officers.json")

    # 6. 驗證 battle_maps/hulao_luoyang_mvp.json
    bmap_path = DATA_DIR / "battle_maps" / "hulao_luoyang_mvp.json"
    if bmap_path in parsed:
        bm = parsed[bmap_path]
        if bm.get("grid_type") != "hex_pointy_top":
            fail(errors, f"[battle_map] grid_type 必須為 hex_pointy_top，實際為 {bm.get('grid_type')}")
        w, h = bm.get("width"), bm.get("height")
        rows = bm.get("rows", [])
        legend = set(bm.get("legend", {}).keys())
        if len(rows) != h:
            fail(errors, f"[battle_map] rows 行數 {len(rows)} != height {h}")
        for r_idx, row in enumerate(rows):
            if len(row) != w:
                fail(errors, f"[battle_map] 第 {r_idx} 行長度 {len(row)} != width {w}")
            bad_chars = set(row) - legend
            if bad_chars:
                fail(errors, f"[battle_map] 第 {r_idx} 行含未定義地形字元: {bad_chars}")
        stypes = {s.get("type") for s in bm.get("structures", [])}
        for req in ("main_castle", "granary"):
            if req not in stypes:
                fail(errors, f"[battle_map] 缺少必要設施: {req}")
        for s in bm.get("structures", []):
            sx, sy = s.get("x", -1), s.get("y", -1)
            if not (0 <= sx < w and 0 <= sy < h):
                fail(errors, f"[battle_map] 設施越界: {s}")
        print(f"[OK] hulao_luoyang_mvp.json：{w}×{h} 六邊形戰場（Pointy-Top Odd-R）與設施驗證通過")
    else:
        fail(errors, "[battle_map] 缺少 data/battle_maps/hulao_luoyang_mvp.json")

    # 7. 驗證 scenarios/01_yellow_turbans.json
    scen_path = DATA_DIR / "scenarios" / "01_yellow_turbans.json"
    if scen_path in parsed:
        scen = parsed[scen_path]
        for fac in scen.get("factions", []):
            rid = fac.get("ruler_id")
            if rid not in officer_ids:
                fail(errors, f"[scenario] 勢力 {fac.get('id')} ruler_id 不存在: {rid}")
            for cid in fac.get("cities", []):
                if cid not in city_ids:
                    fail(errors, f"[scenario] 勢力 {fac.get('id')} 引用不存在城池: {cid}")
            for oid in fac.get("officers", []):
                if oid not in officer_ids:
                    fail(errors, f"[scenario] 勢力 {fac.get('id')} 引用不存在武將: {oid}")
        print(f"[OK] 01_yellow_turbans.json：{len(scen.get('factions', []))} 勢力引用驗證通過")
    else:
        fail(errors, "[scenario] 缺少 data/scenarios/01_yellow_turbans.json")

    # 8. 驗證 consorts/sample_consorts.json（後宮妃嬪外鍵與四圍範圍）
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
            for k in ("war", "int", "pol", "cha"):
                v = stats.get(k)
                if not isinstance(v, int) or not (1 <= v <= 100):
                    fail(errors, f"[consorts] {csid} stats.{k} 超出 1..100: {v}")
            for sid in cs.get("inheritable_skills", []):
                if sid not in officer_skill_ids:
                    fail(errors, f"[consorts] {csid} 引用不存在特技: {sid}")
        print(f"[OK] sample_consorts.json：{len(consorts)} 位名媛外鍵與四圍驗證通過")
    else:
        fail(errors, "[consorts] 缺少 data/consorts/sample_consorts.json")

    # 9. 驗證 consorts/historical_princesses.json（諸侯公主考據與 Clean-Room 禁詞檢核）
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
                    fail(errors, f"[princesses] Clean-Room 違規禁詞 '{bad}' 出現於 {pid}")
            tier = p.get("historical_tier")
            if tier not in valid_tiers:
                fail(errors, f"[princesses] {pid} historical_tier 不合法: {tier}")
            hc = p.get("home_city")
            if hc not in city_ids:
                fail(errors, f"[princesses] {pid} 的 home_city 不存在: {hc}")
            stats = p.get("stats", {})
            for k in ("war", "int", "pol", "cha"):
                v = stats.get(k)
                if not isinstance(v, int) or not (1 <= v <= 100):
                    fail(errors, f"[princesses] {pid} stats.{k} 超出 1..100: {v}")
            for sid in p.get("inheritable_skills", []):
                if sid not in officer_skill_ids:
                    fail(errors, f"[princesses] {pid} 引用不存在特技: {sid}")
        print(f"[OK] historical_princesses.json：{len(princesses)} 位諸侯公主/郡主外鍵與 Clean-Room 驗證通過")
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

    if errors:
        print("\n[FAILED] 發現以下資料錯誤：", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print("\n[PASS] 所有資料結構、外鍵與 47 城連通性檢查全數通過！")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
