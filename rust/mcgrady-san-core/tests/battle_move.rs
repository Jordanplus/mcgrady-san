//! 戰鬥狀態：快照、可走格與移動指令（`P1-10a`）。

use std::collections::BTreeMap;
use std::path::Path;

use mcgrady_san_core::battle::*;
use mcgrady_san_core::data::*;
use mcgrady_san_core::grid::*;
use serde_json::{Value, json};

fn read(rel: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../data")
        .join(rel);
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// 虎牢關的四份規則資料加編制檔，測試可以先改再開戰。
struct Files {
    constants: Value,
    map: Value,
    setup: Value,
}

impl Files {
    fn hulao() -> Self {
        Self {
            constants: read("rules/constants.json"),
            map: read("battle_maps/hulao_luoyang_mvp.json"),
            setup: read("battle_setups/hulao_mvp.json"),
        }
    }

    /// 平地 9×5，只留雙方總大將：曹操（魚鱗，機動 16）在 (1, 2)，何進在 (7, 2)。
    fn duel() -> Self {
        let mut f = Self::hulao();
        f.map["width"] = json!(9);
        f.map["height"] = json!(5);
        f.map["rows"] = json!([
            "C........",
            ".........",
            ".........",
            ".........",
            "........."
        ]);
        f.map["structures"] = json!([{ "type": "main_castle", "x": 0, "y": 0, "label_zh": "t" }]);
        f.map["deploy_zones"] = json!({ "attacker": [], "defender": [] });
        for (side, cell) in [("attacker", [1, 2]), ("defender", [7, 2])] {
            let units = f.setup[side]["units"].as_array_mut().unwrap();
            units.retain(|u| u["is_commander"] == true);
            units[0]["cell"] = json!(cell);
        }
        f
    }

    fn start(&self) -> Result<Battle, LoadError> {
        Battle::new(
            Constants::from_json(&self.constants.to_string())?,
            Formations::from_json(&read("rules/formations.json").to_string())?,
            &Officers::from_json(&read("officers/sample_officers.json").to_string())?,
            BattleMap::from_json(&self.map.to_string())?,
            BattleSetup::from_json(&self.setup.to_string())?,
        )
    }
}

fn reach(b: &Battle, unit: usize) -> BTreeMap<(i32, i32), u32> {
    let cells = b.reachable(unit).unwrap();
    cells
        .iter()
        .map(|r| ((r.cell.x, r.cell.y), r.cost))
        .collect()
}

/// 直接讀 JSON、不用 core 的座標與尋路，逐輪鬆弛到不再變動，拿來對照可走格。
fn brute_force(files: &Files, unit: usize) -> BTreeMap<(i32, i32), u32> {
    let table = read("rules/formations.json");
    let mut units = Vec::new();
    for side in ["attacker", "defender"] {
        for u in files.setup[side]["units"].as_array().unwrap() {
            let at = |i: usize| u["cell"][i].as_i64().unwrap() as i32;
            units.push((side, (at(0), at(1)), u["formation"].clone()));
        }
    }
    let (side, start, formation) = units[unit].clone();
    let formations = table["formations"].as_array().unwrap();
    let formation = formations.iter().find(|f| f["id"] == formation).unwrap();
    let mobility = formation["mobility"].as_u64().unwrap() as u32;
    let near = |(x, y): (i32, i32)| {
        let k = x + (y & 1);
        [
            (x + 1, y),
            (x - 1, y),
            (k, y - 1),
            (k - 1, y - 1),
            (k, y + 1),
            (k - 1, y + 1),
        ]
    };
    let taken = |c, friend| units.iter().any(|u| u.1 == c && (u.0 == side) == friend);
    let stop = |c| near(c).into_iter().any(|n| taken(n, false));
    let cost = |c: (i32, i32)| -> Option<u32> {
        let row = files.map["rows"]
            .get(usize::try_from(c.1).ok()?)?
            .as_str()?;
        let tile = row.chars().nth(usize::try_from(c.0).ok()?)?;
        let terrain = files.map["legend"][tile.to_string()].as_str()?;
        let kind = formation["terrain_type"].as_str()?;
        let cost = table["terrain_move_cost"][terrain][kind].as_u64()? as u32;
        let blocked = taken(c, false) || (taken(c, true) && stop(c));
        (cost < 99 && !blocked).then_some(cost)
    };
    let mut best = BTreeMap::from([(start, 0)]);
    loop {
        let mut next = best.clone();
        for (&c, &spent) in &best {
            if c != start && stop(c) {
                continue;
            }
            for n in near(c) {
                let Some(total) = cost(n).map(|step| spent + step) else {
                    continue;
                };
                if total <= mobility && next.get(&n).is_none_or(|&old| total < old) {
                    next.insert(n, total);
                }
            }
        }
        if next == best {
            break;
        }
        best = next;
    }
    best.retain(|&c, _| c != start && !taken(c, true));
    best
}

#[test]
fn every_unit_agrees_with_brute_force() {
    let mut files = Files::hulao();
    let check = |files: &Files| {
        let battle = files.start().unwrap();
        for unit in 0..10 {
            assert_eq!(
                reach(&battle, unit),
                brute_force(files, unit),
                "部隊 {unit}"
            );
        }
    };
    check(&files);
    // 雙方混在關東的平地上，每一隊都被對方的控制區影響。
    let mixed = [
        ("attacker", [[13, 4], [15, 6], [17, 8], [14, 10], [18, 3]]),
        ("defender", [[15, 4], [17, 6], [14, 8], [16, 10], [15, 12]]),
    ];
    for (side, cells) in mixed {
        for (i, cell) in cells.iter().enumerate() {
            files.setup[side]["units"][i]["cell"] = json!(cell);
        }
    }
    check(&files);
}

fn go(unit: usize, x: i32, y: i32) -> Command {
    Command::Move {
        unit,
        to: Cell::new(x, y),
    }
}

#[test]
fn snapshot_matches_the_data_files() {
    let files = Files::hulao();
    let battle = files.start().unwrap();
    let snap = serde_json::to_value(battle.snapshot()).unwrap();

    let rows = files.map["rows"].as_array().unwrap();
    let expected: Vec<&Value> = rows
        .iter()
        .flat_map(|r| r.as_str().unwrap().chars())
        .map(|c| &files.map["legend"][c.to_string()])
        .collect();
    assert_eq!(expected.len(), 320);
    let terrain = snap["map"]["terrain"].as_array().unwrap();
    assert_eq!(terrain.iter().collect::<Vec<_>>(), expected);
    assert_eq!(
        (&snap["map"]["width"], &snap["map"]["height"]),
        (&json!(20), &json!(16))
    );
    let castle = &snap["map"]["structures"][0];
    assert_eq!(
        (&castle["type"], &castle["x"], &castle["y"]),
        (&json!("main_castle"), &json!(1), &json!(7))
    );

    // 編號：攻方在前、守方在後，各照編制檔順序。
    let mut wanted = Vec::new();
    for side in ["attacker", "defender"] {
        for u in files.setup[side]["units"].as_array().unwrap() {
            wanted.push((side, u));
        }
    }
    let units = snap["units"].as_array().unwrap();
    assert_eq!(units.len(), 10);
    for (got, (side, u)) in units.iter().zip(wanted) {
        assert_eq!(got["side"], side);
        assert_eq!(got["moved"], false);
        for key in [
            "officer_id",
            "is_commander",
            "unit_class",
            "troops",
            "morale",
            "formation",
            "facing",
            "cell",
        ] {
            assert_eq!(got[key], u[key], "{key}");
        }
    }
    assert_eq!(units[0]["name_zh"], "張飛");
    assert_eq!(
        (&units[0]["formation_zh"], &units[0]["mobility"]),
        (&json!("鋒矢"), &json!(18))
    );
}

#[test]
fn reach_uses_the_units_formation_and_the_weather() {
    let mut files = Files::duel();
    files.constants["battle"]["movement"]["zoc_enabled"] = json!(false);
    // 魚鱗 16 點、平地每格 2 點：8 步內全圖都到得了，扣掉自己與敵軍。
    let reach_sunny = reach(&files.start().unwrap(), 0);
    assert_eq!(reach_sunny.len(), 45 - 2);
    assert_eq!(reach_sunny[&(3, 2)], 4);
    assert!(!reach_sunny.contains_key(&(1, 2)), "不含原地");

    // 豪雨 1.5 倍，每格 3 點，只走得到 5 步。
    files.setup["initial_weather"] = json!("storm");
    let stormy = reach(&files.start().unwrap(), 0);
    assert_eq!(stormy[&(6, 2)], 15);
    assert!(!stormy.contains_key(&(8, 2)));

    // 方圓只有 10 點，晴天也是 5 步。
    files.setup["initial_weather"] = json!("sunny");
    files.setup["attacker"]["units"][0]["formation"] = json!("fang_yuan");
    let slow = reach(&files.start().unwrap(), 0);
    assert_eq!(slow[&(6, 2)], 10);
    assert!(!slow.contains_key(&(8, 2)));
}

#[test]
fn enemies_block_and_their_neighbours_stop_the_march() {
    // 高度 1 的走廊：敵軍在 (4, 0)，過不去。
    let mut files = Files::duel();
    files.map["height"] = json!(1);
    files.map["rows"] = json!(["C........"]);
    files.setup["attacker"]["units"][0]["cell"] = json!([1, 0]);
    files.setup["defender"]["units"][0]["cell"] = json!([4, 0]);
    let cells: Vec<_> = reach(&files.start().unwrap(), 0).into_keys().collect();
    assert_eq!(cells, [(0, 0), (2, 0), (3, 0)]);

    // 開闊地：敵軍在 (4, 2)，要到它正後方的 (5, 2)。緊貼著繞過去要 5 步，但會踩進控制區；
    // 走外圈是 1 步到外圈、5 步繞到 (5, 1)、1 步進去，共 7 步。
    let mut files = Files::duel();
    files.setup["defender"]["units"][0]["cell"] = json!([4, 2]);
    let with_zoc = reach(&files.start().unwrap(), 0);
    files.constants["battle"]["movement"]["zoc_enabled"] = json!(false);
    let without = reach(&files.start().unwrap(), 0);
    assert_eq!(with_zoc[&(3, 2)], 4, "控制區內可以停");
    assert_eq!((with_zoc[&(5, 2)], without[&(5, 2)]), (14, 10));
    assert!(!with_zoc.contains_key(&(4, 2)) && !without.contains_key(&(4, 2)));
}

#[test]
fn friends_are_crossed_but_not_shared() {
    let mut files = Files::duel();
    files.map["height"] = json!(1);
    files.map["rows"] = json!(["C........"]);
    files.setup["attacker"]["units"][0]["cell"] = json!([1, 0]);
    files.setup["defender"]["units"][0]["cell"] = json!([8, 0]);
    let mut friend = files.setup["attacker"]["units"][0].clone();
    friend["officer_id"] = json!("guan_yu");
    friend["is_commander"] = json!(false);
    friend["cell"] = json!([3, 0]);
    files.setup["attacker"]["units"]
        .as_array_mut()
        .unwrap()
        .push(friend);
    let cells: Vec<_> = reach(&files.start().unwrap(), 0).into_keys().collect();
    assert_eq!(cells, [(0, 0), (2, 0), (4, 0), (5, 0), (6, 0), (7, 0)]);
}

#[test]
fn moving_updates_only_that_unit_and_only_once() {
    let mut battle = Files::hulao().start().unwrap();
    let before = battle.units().to_vec();
    let target = battle.reachable(0).unwrap()[0].cell;

    battle
        .apply(Command::Move {
            unit: 0,
            to: target,
        })
        .unwrap();
    let mut expected = before.clone();
    expected[0].cell = target;
    expected[0].moved = true;
    assert_eq!(battle.units(), expected);

    assert_eq!(battle.reachable(0), Ok(Vec::new()));
    let home = before[0].cell;
    assert_eq!(
        battle.apply(Command::Move { unit: 0, to: home }),
        Err(CommandError::AlreadyMoved)
    );
    assert_eq!(battle.units(), expected);
    // 空出來的格子，友軍可以站上去。
    battle.apply(Command::Move { unit: 1, to: home }).unwrap();
}

#[test]
fn illegal_moves_change_nothing() {
    let mut battle = Files::hulao().start().unwrap();
    let before = battle.units().to_vec();
    let cases = [
        (go(10, 17, 5), CommandError::NoSuchUnit),
        (go(0, 17, 5), CommandError::OutOfReach), // 原地
        (go(0, 18, 6), CommandError::OutOfReach), // 友軍
        (go(0, 1, 7), CommandError::OutOfReach),  // 太遠
        (go(0, -1, 0), CommandError::OutOfReach), // 地圖外
        (go(0, 20, 5), CommandError::OutOfReach),
    ];
    for (command, error) in cases {
        assert_eq!(battle.apply(command), Err(error), "{command:?}");
        assert_eq!(battle.units(), before);
    }
    assert_eq!(battle.reachable(10), Err(CommandError::NoSuchUnit));
}

#[test]
fn command_json_format() {
    let command = go(3, 12, 7);
    let text = r#"{"move":{"unit":3,"to":[12,7]}}"#;
    assert_eq!(serde_json::to_string(&command).unwrap(), text);
    assert_eq!(serde_json::from_str::<Command>(text).unwrap(), command);
    let extra = r#"{"move":{"unit":3,"to":[12,7],"facing":"E"}}"#;
    assert!(serde_json::from_str::<Command>(extra).is_err());
}

#[test]
fn mismatched_files_are_rejected() {
    fn check(edit: impl Fn(&mut Files), reason: &str) {
        let mut files = Files::hulao();
        edit(&mut files);
        let error = files.start().unwrap_err().to_string();
        assert!(error.contains(reason), "{error}");
    }
    check(
        |f| f.setup["map_id"] = json!("other"),
        "編制檔要用地圖 other",
    );
    check(
        |f| f.setup["defender"]["units"][2]["officer_id"] = json!("nobody"),
        "武將檔沒有 nobody",
    );
    check(
        |f| f.setup["attacker"]["units"][0]["cell"] = json!([20, 5]),
        "超出地圖",
    );
}
