//! 用 repo 內的真實資料驗證載入器。

use std::fs;
use std::path::{Path, PathBuf};

use mcgrady_san_core::data::*;
use mcgrady_san_core::grid::{Cell, Direction};
use serde_json::Value;

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn read(rel: &str) -> String {
    fs::read_to_string(data_dir().join(rel)).unwrap()
}

/// 把 `from` 換成 `to` 之後的內容；`from` 必須存在。
fn broken(rel: &str, from: &str, to: &str) -> String {
    let text = read(rel);
    assert!(text.contains(from), "{rel} 找不到 {from}");
    text.replacen(from, to, 1)
}

const MAP: &str = "battle_maps/hulao_luoyang_mvp.json";
const SETUP: &str = "battle_setups/hulao_mvp.json";
const OFFICERS: &str = "officers/sample_officers.json";

#[test]
fn every_data_file_is_valid_json() {
    fn walk(dir: &Path, count: &mut usize) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, count);
            } else if path.extension().is_some_and(|e| e == "json") {
                let text = fs::read_to_string(&path).unwrap();
                serde_json::from_str::<serde_json::Value>(&text)
                    .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                *count += 1;
            }
        }
    }
    let mut count = 0;
    walk(&data_dir(), &mut count);
    assert!(count >= 30, "只找到 {count} 個 JSON");
}

#[test]
fn constants_match_grid_directions() {
    let battle = Constants::from_json(&read("rules/constants.json"))
        .unwrap()
        .battle;
    for (i, d) in battle.directions.iter().enumerate() {
        assert_eq!(
            (d.id, d.code, (d.dq, d.dr)),
            (i, Direction::ALL[i], d.code.axial())
        );
    }
    assert_eq!(battle.winds, Direction::ALL);
    assert_eq!((battle.max_days, battle.max_troops_per_unit), (30, 20_000));
    let d = &battle.direction_damage_multiplier;
    assert_eq!(
        [d.front, d.front_flank, d.rear_flank, d.rear],
        [1.0, 1.15, 1.25, 1.4]
    );
    assert_eq!(battle.weathers, Weather::ALL);
    // 使用者核可的結構性規則（G2、G22），改動要先經同意
    assert_eq!(battle.turn.first_side, Side::Attacker);
    assert_eq!(
        battle.turn.day_end_order,
        [
            DayEndStep::Fire,
            DayEndStep::Weather,
            DayEndStep::Supply,
            DayEndStep::Wounded,
            DayEndStep::Rout,
            DayEndStep::Victory
        ]
    );
    assert!(battle.movement.zoc_enabled);
}

#[test]
fn formations_load() {
    let data = Formations::from_json(&read("rules/formations.json")).unwrap();
    let f = data.get(FormationId::YuLin);
    assert_eq!(
        (f.name_zh.as_str(), f.terrain_type, f.mobility),
        ("魚鱗", TerrainType::Plain, 16)
    );
    assert!(data.get(FormationId::HeYi).flags.can_joint_attack);
    assert_eq!(
        data.terrain_defense
            .row(Terrain::Forest)
            .get(TerrainType::Mountain),
        10
    );
    assert_eq!(
        data.terrain_move_cost
            .row(Terrain::Water)
            .get(TerrainType::Plain),
        Some(6)
    );
    // 99 是不可通行
    assert_eq!(
        data.terrain_move_cost
            .row(Terrain::Mountain)
            .get(TerrainType::Water),
        None
    );
}

#[test]
fn units_ranks_officers_and_map_load() {
    let units = Units::from_json(&read("rules/units.json")).unwrap();
    assert_eq!(units.matchup(UnitClass::Cavalry, UnitClass::Archer), 1.2);
    assert_eq!(units.matchup(UnitClass::Archer, UnitClass::Cavalry), 0.85);

    let ranks = Ranks::from_json(&read("rules/ranks.json")).unwrap();
    assert_eq!(ranks.general_ranks[0].max_troops, 9_000);

    let officers = Officers::from_json(&read(OFFICERS)).unwrap().officers;
    let liu_bei = officers.iter().find(|o| o.id == "liu_bei").unwrap();
    assert_eq!(
        (liu_bei.stats.lea, liu_bei.stats.war, liu_bei.valor),
        (76, 75, 800)
    );
    assert_eq!(liu_bei.courtesy_zh.as_deref(), Some("玄德"));

    let map = BattleMap::from_json(&read(MAP)).unwrap();
    assert_eq!((map.width(), map.height()), (20, 16));
    assert_eq!(map.main_castle(), Cell::new(1, 7));
    assert_eq!(map.terrain(Cell::new(10, 7)), Some(Terrain::Pass));
    assert_eq!(map.deploy_zones.attacker[0], Cell::new(17, 5));
    assert_eq!(map.terrain(Cell::new(20, 0)), None);
    assert_eq!(map.terrain(Cell::new(0, -1)), None);
}

/// 編制照 G1。這份檔案是過關量測的固定對象，改到這裡要先經使用者同意。
#[test]
fn hulao_setup_matches_approved_lineup() {
    let setup = BattleSetup::from_json(&read(SETUP)).unwrap();
    assert_eq!(
        (setup.map_id.as_str(), setup.month),
        ("hulao_luoyang_mvp", 3)
    );
    assert_eq!(setup.initial_weather, Weather::Sunny);
    assert_eq!(setup.initial_wind, None);
    use FormationId::*;
    use UnitClass::*;
    let attacker = [
        ((17, 5), "zhang_fei", FengShi, Cavalry),
        ((18, 6), "zhang_jiao", JiXing, Archer),
        ((17, 7), "guan_yu", YanYue, Infantry),
        ((18, 8), "cao_cao", YuLin, Infantry),
        ((17, 9), "liu_bei", HeYi, Infantry),
    ];
    let defender = [
        ((10, 7), "zhuge_liang", FangYuan, Infantry),
        ((8, 7), "zhou_yu", YanXing, Archer),
        ((10, 13), "zhao_yun", YanYue, Infantry),
        ((2, 6), "lv_bu", FengShi, Cavalry),
        ((2, 8), "he_jin", HengE, Infantry),
    ];
    for (side, want, facing, commander) in [
        (&setup.attacker, attacker, Direction::W, "cao_cao"),
        (&setup.defender, defender, Direction::E, "he_jin"),
    ] {
        assert_eq!(side.food, 100_000);
        assert_eq!(side.units.len(), want.len());
        for (u, (cell, officer, formation, class)) in side.units.iter().zip(want) {
            assert_eq!((u.cell.x, u.cell.y), cell);
            assert_eq!(u.officer_id, officer);
            assert_eq!((u.formation, u.unit_class), (formation, class));
            assert_eq!((u.troops, u.morale, u.training), (10_000, 80, 80));
            assert_eq!((u.facing, u.is_commander), (facing, officer == commander));
        }
    }
}

#[test]
fn courtesy_name_may_be_null_but_not_missing() {
    let null = broken(
        OFFICERS,
        r#""courtesy_zh": "玄德""#,
        r#""courtesy_zh": null"#,
    );
    assert_eq!(
        Officers::from_json(&null).unwrap().officers[0].courtesy_zh,
        None
    );
    let missing = broken(OFFICERS, r#""courtesy_zh": "玄德","#, "");
    assert!(Officers::from_json(&missing).is_err());
}

/// 每個檔案至少一種壞法，而且錯誤訊息要指出正確的原因。
#[test]
fn broken_data_is_rejected() {
    fn check<T>(result: Result<T, LoadError>, reason: &str) {
        let Err(err) = result else {
            panic!("壞資料被放行，應該要抓到：{reason}")
        };
        assert!(
            err.to_string().contains(reason),
            "預期含 {reason}，得到 {err}"
        );
    }
    let form = |a, b| Formations::from_json(&broken("rules/formations.json", a, b));
    check(form(r#""mobility""#, r#""mobilty""#), "mobilty");
    check(form(r#""def": 6,"#, r#""def": 6, "extra": 1,"#), "extra");
    check(
        form(r#""id": "zhui_xing""#, r#""id": "zhui_xin""#),
        "zhui_xin",
    );
    check(
        form(r#""id": "zhui_xing""#, r#""id": "gou_xing""#),
        "陣型 id 重複",
    );
    check(
        form(r#""terrain_type": "plain""#, r#""terrain_type": "mixed""#),
        "mixed",
    );
    check(
        form(
            r#""terrain_move_cost": {"#,
            r#""terrain_move_cost": { "lava": {},"#,
        ),
        "lava",
    );
    check(
        form(r#""castle": { "plain": 1,"#, r#""castle": { "plain": 0,"#),
        "不可為 0",
    );
    check(
        form(r#""schema_version": 1"#, r#""schema_version": 2"#),
        "schema_version",
    );

    let consts = |a: &str, b: &str| Constants::from_json(&broken("rules/constants.json", a, b));
    check(
        consts(r#""max_days""#, r#""max_day""#),
        "unknown field `max_day`",
    );
    check(consts(r#""fog_of_war""#, r#""fog_of_wars""#), "fog_of_wars");
    check(consts(r#""rear_flank""#, r#""rear_flnk""#), "rear_flnk");
    for (row, day) in [
        (r#""sunny": 60, "cloudy": "#, "Sunny"),
        (r#""sunny": 30, "cloudy": "#, "Cloudy"),
        (r#""sunny": 10, "cloudy": "#, "Rain"),
        (r#""sunny": 0,  "cloudy": "#, "Storm"),
    ] {
        // 在陰天機率前面補一個 1，讓該列總和多 100
        let bad = row.replace(r#""cloudy": "#, r#""cloudy": 1"#);
        check(
            consts(row, &bad),
            &format!("{day} 的天候轉移機率總和是 200"),
        );
    }
    check(
        consts(r#""rain": 40, "storm": 15"#, r#""rain": 40, "storm": 14"#),
        "Rain 的天候轉移機率總和是 99",
    );
    for (reroll, sum) in [("9", 99), ("11", 101)] {
        let bad = format!(r#""reroll": {reroll}"#);
        check(
            consts(r#""reroll": 10"#, &bad),
            &format!("風向變化機率總和是 {sum}"),
        );
    }
    check(
        consts(r#""rout", "victory""#, r#""rout", "rout""#),
        "day_end_order 有重複",
    );

    let units = |a, b| Units::from_json(&broken("rules/units.json", a, b));
    check(
        units(r#""class_matchup_matrix""#, r#""class_matchup""#),
        "unknown field `class_matchup`",
    );
    let ranks = |a, b| Ranks::from_json(&broken("rules/ranks.json", a, b));
    check(
        ranks(r#""required_valor""#, r#""valor""#),
        "unknown field `valor`",
    );
    let officers = |a, b| Officers::from_json(&broken(OFFICERS, a, b));
    check(officers(r#""lea""#, r#""lead""#), "lead");
    check(officers(r#""he_yi""#, r#""he_yii""#), "he_yii");

    let map = |a, b| BattleMap::from_json(&broken(MAP, a, b));
    check(map("odd_r_offset", "even_r_offset"), "even_r_offset");
    check(map(r#""T": "forest""#, r#""T": "jungle""#), "jungle");
    check(map(".S...T.", ".S...X."), "未定義的地形字元");
    check(map(".S...T.", ".S...T"), "第 2 行長度");
    check(map(r#""height": 16"#, r#""height": 17"#), "height");
    check(map("[17, 5]", "[20, 5]"), "超出地圖");
    check(
        map(r#""granary", "side": "defender""#, r#""granary""#),
        "糧庫 (3, 10) missing field `side`",
    );
    check(
        map(r#""type": "gate""#, r#""type": "gate", "side": "attacker""#),
        "(10, 13) 不是糧庫，unknown field `side`",
    );
    check(map(r#""main_castle""#, r#""granary""#), "main_castle");
    check(map(r#""width": 20"#, r#""width": 0"#), "width");
    // 不可先照宣告的寬度配置記憶體
    check(
        map(r#""width": 20"#, r#""width": 100000000000000000"#),
        "第 0 行長度",
    );
    check(
        map(
            r#""type": "granary", "side": "defender""#,
            r#""type": "main_castle""#,
        ),
        "main_castle",
    );
    check(
        map(
            r#""side": "defender", "x": 3"#,
            r#""side": "defender", "x": 20"#,
        ),
        "超出地圖",
    );
    check(map("[2, 8]]", "[2, 16]]"), "超出地圖");
    let setup = |a, b| BattleSetup::from_json(&broken(SETUP, a, b));
    check(
        setup(r#""is_commander": false"#, r#""is_commander": true"#),
        "attacker 有 2 位總大將",
    );
    check(
        setup(r#""is_commander": true"#, r#""is_commander": false"#),
        "attacker 有 0 位總大將",
    );
    check(setup("[17, 5]", "[10, 7]"), "(10, 7) 有兩隊以上");
    check(setup("[17, 5]", "[18, 6]"), "(18, 6) 有兩隊以上");
    for (from, to, count) in [(false, true, 2), (true, false, 0)] {
        let mut bad: Value = serde_json::from_str(&read(SETUP)).unwrap();
        let units = bad["defender"]["units"].as_array_mut().unwrap();
        let unit = units
            .iter_mut()
            .find(|u| u["is_commander"] == from)
            .unwrap();
        unit["is_commander"] = to.into();
        check(
            BattleSetup::from_json(&bad.to_string()),
            &format!("defender 有 {count} 位總大將"),
        );
    }
    check(
        setup(r#""initial_wind": null"#, r#""initial_wind": "N""#),
        "unknown variant `N`",
    );
    check(
        units(r#""id": "cavalry""#, r#""id": "infantry""#),
        "基礎兵科 id 重複",
    );
}

type Loader = fn(&str) -> Result<(), LoadError>;

/// 強型別檔案、載入函式，以及不用走訪的頂層區段。
const TYPED: [(&str, Loader, &[&str]); 7] = [
    (
        "rules/formations.json",
        |s| Formations::from_json(s).map(drop),
        &[],
    ),
    (
        "rules/units.json",
        |s| Units::from_json(s).map(drop),
        &["elite_units"],
    ),
    ("rules/ranks.json", |s| Ranks::from_json(s).map(drop), &[]),
    (OFFICERS, |s| Officers::from_json(s).map(drop), &[]),
    (SETUP, |s| BattleSetup::from_json(s).map(drop), &[]),
    // legend 的 key 是地形字元，不是欄位
    (MAP, |s| BattleMap::from_json(s).map(drop), &["legend"]),
    (
        "rules/constants.json",
        |s| Constants::from_json(s).map(drop),
        &[
            "strategic",
            "pk_wall_skills",
            "dynasty_harem",
            "fog_of_war",
            "seasonal_tactics",
            "replay_and_camera",
            "endgame",
            "game_modes",
        ],
    ),
];

/// 每一個物件的 JSON pointer，不進入 `skip` 的頂層區段。
fn objects(v: &Value, at: String, skip: &[&str], out: &mut Vec<String>) {
    match v {
        Value::Object(o) => {
            out.push(at.clone());
            for (k, child) in o {
                if !(at.is_empty() && skip.contains(&k.as_str())) {
                    objects(child, format!("{at}/{k}"), skip, out);
                }
            }
        }
        Value::Array(a) => {
            for (i, child) in a.iter().enumerate() {
                objects(child, format!("{at}/{i}"), skip, out);
            }
        }
        _ => {}
    }
}

/// 走訪每一層物件：多一個欄位、少任何一個欄位都必須載入失敗。
#[test]
fn every_object_rejects_extra_and_missing_fields() {
    for (file, load, skip) in TYPED {
        let good: Value = serde_json::from_str(&read(file)).unwrap();
        load(&good.to_string()).unwrap();
        let mut found = Vec::new();
        objects(&good, String::new(), skip, &mut found);
        for at in found {
            let mut bad = good.clone();
            let fields = bad.pointer_mut(&at).unwrap().as_object_mut().unwrap();
            let names: Vec<String> = fields.keys().cloned().collect();
            fields.insert("zz".into(), 1.into());
            let err = load(&bad.to_string()).expect_err(&format!("{file} {at} 放行多餘欄位"));
            assert!(
                err.to_string().contains("unknown field `zz`"),
                "{file} {at}: {err}"
            );
            for name in names.iter().filter(|n| *n != "verified_in_video") {
                let mut bad = good.clone();
                bad.pointer_mut(&at)
                    .unwrap()
                    .as_object_mut()
                    .unwrap()
                    .remove(name);
                let err = load(&bad.to_string()).expect_err(&format!("{file} {at} 缺 {name}"));
                let want = format!("missing field `{name}`");
                assert!(err.to_string().contains(&want), "{file} {at}: {err}");
            }
        }
    }
}

/// 查表函式的每一格都要和 JSON 相同，抓欄位接錯。
#[test]
fn table_lookups_match_json() {
    let raw: Value = serde_json::from_str(&read("rules/formations.json")).unwrap();
    let data = Formations::from_json(&read("rules/formations.json")).unwrap();
    let terrains = [
        "castle", "pass", "plain", "road", "forest", "mountain", "swamp", "water",
    ];
    let types = ["plain", "mountain", "water", "hybrid"];
    for (terrain, tn) in Terrain::ALL.into_iter().zip(terrains) {
        for (kind, kn) in TerrainType::ALL.into_iter().zip(types) {
            let defense = data.terrain_defense.row(terrain).get(kind);
            assert_eq!(raw["terrain_defense"][tn][kn], defense, "{tn} {kn}");
            let cost = data.terrain_move_cost.row(terrain).get(kind);
            assert_eq!(
                raw["terrain_move_cost"][tn][kn],
                cost.unwrap_or(99),
                "{tn} {kn}"
            );
        }
    }
    let raw: Value = serde_json::from_str(&read("rules/units.json")).unwrap();
    let units = Units::from_json(&read("rules/units.json")).unwrap();
    use UnitClass::*;
    let classes = [
        (Infantry, "infantry"),
        (Cavalry, "cavalry"),
        (Archer, "archer"),
        (Navy, "navy"),
    ];
    for (a, an) in classes {
        for (d, dn) in classes {
            assert_eq!(
                raw["class_matchup_matrix"][an][dn],
                units.matchup(a, d),
                "{an} {dn}"
            );
        }
    }
}

/// 天候表的每一格都要和 JSON 相同；外層是今天、內層是明天。
#[test]
fn weather_tables_match_json() {
    let raw: Value = serde_json::from_str(&read("rules/constants.json")).unwrap();
    let raw = &raw["battle"];
    let battle = Constants::from_json(&read("rules/constants.json"))
        .unwrap()
        .battle;
    let names = ["sunny", "cloudy", "rain", "storm"];
    for (a, an) in Weather::ALL.into_iter().zip(names) {
        let cost = battle.movement.weather_cost_percent.get(a);
        assert_eq!(raw["movement"]["weather_cost_percent"][an], *cost, "{an}");
        for (b, bn) in Weather::ALL.into_iter().zip(names) {
            let p = battle.weather.transition_percent.get(a).get(b);
            assert_eq!(
                raw["weather"]["transition_percent"][an][bn], *p,
                "{an} {bn}"
            );
        }
    }
}

#[test]
fn move_cost_99_and_above_is_impassable() {
    for (raw, want) in [("98", Some(98)), ("99", None), ("100", None)] {
        let to = format!(r#""castle": {{ "plain": {raw},"#);
        let json = broken("rules/formations.json", r#""castle": { "plain": 1,"#, &to);
        let data = Formations::from_json(&json).unwrap();
        assert_eq!(
            data.terrain_move_cost
                .row(Terrain::Castle)
                .get(TerrainType::Plain),
            want
        );
    }
}
