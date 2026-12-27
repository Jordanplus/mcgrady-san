//! 用 repo 內的真實資料驗證載入器。

use std::fs;
use std::path::{Path, PathBuf};

use mcgrady_san_core::data::*;
use mcgrady_san_core::grid::{Cell, Direction};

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
    assert!(count >= 27, "只找到 {count} 個 JSON");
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
    assert_eq!(battle.direction_damage_multiplier.rear, 1.4);
    assert_eq!(battle.weathers[3], Weather::Storm);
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

    let consts = |a, b| Constants::from_json(&broken("rules/constants.json", a, b));
    check(consts(r#""max_days""#, r#""max_day""#), "max_day");
    check(consts(r#""fog_of_war""#, r#""fog_of_wars""#), "fog_of_wars");
    check(consts(r#""rear_flank""#, r#""rear_flnk""#), "rear_flnk");

    let units = |a, b| Units::from_json(&broken("rules/units.json", a, b));
    check(
        units(r#""class_matchup_matrix""#, r#""class_matchup""#),
        "class_matchup",
    );
    let ranks = |a, b| Ranks::from_json(&broken("rules/ranks.json", a, b));
    check(ranks(r#""required_valor""#, r#""valor""#), "valor");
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
    check(map(r#""main_castle""#, r#""granary""#), "main_castle");
}
