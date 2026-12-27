//! 六邊形座標與尋路。

use std::collections::BTreeSet;
use std::path::Path as FsPath;

use mcgrady_san_core::data::*;
use mcgrady_san_core::grid::*;

fn read(rel: &str) -> String {
    std::fs::read_to_string(
        FsPath::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data")
            .join(rel),
    )
    .unwrap()
}

fn formations() -> Formations {
    Formations::from_json(&read("rules/formations.json")).unwrap()
}

fn hulao() -> BattleMap {
    BattleMap::from_json(&read("battle_maps/hulao_luoyang_mvp.json")).unwrap()
}

/// 測試用地圖，字元與虎牢關的圖例相同。主城只是載入器要求要有，位置在 (0, 0)。
fn map(rows: &[&str]) -> BattleMap {
    let json = serde_json::json!({
        "schema_version": 1, "id": "t", "name_zh": "t",
        "grid_type": "hex_pointy_top", "storage_layout": "odd_r_offset",
        "width": rows[0].len(), "height": rows.len(),
        "legend": { ".": "plain", "=": "road", "T": "forest", "^": "mountain",
                    "~": "water", "S": "swamp", "C": "castle", "P": "pass" },
        "rows": rows,
        "structures": [{ "type": "main_castle", "x": 0, "y": 0, "label_zh": "t" }],
        "deploy_zones": { "attacker": [], "defender": [] }
    });
    BattleMap::from_json(&json.to_string()).unwrap()
}

fn cells(list: &[(i32, i32)]) -> BTreeSet<Cell> {
    list.iter().map(|&(x, y)| Cell::new(x, y)).collect()
}

/// 不用啟發值、逐輪鬆弛的最短成本，拿來和 A* 對照。
fn brute_force(q: &MoveQuery, start: Cell) -> Vec<(Cell, u32)> {
    let (w, h) = (q.map.width() as i32, q.map.height() as i32);
    let all: Vec<Cell> = (0..h)
        .flat_map(|y| (0..w).map(move |x| Cell::new(x, y)))
        .collect();
    let mut best: Vec<(Cell, u32)> = vec![(start, 0)];
    loop {
        let mut changed = false;
        for &c in &all {
            let Some(step) = q.enter_cost(c) else {
                continue;
            };
            let Some(via) = best
                .iter()
                .filter(|(b, _)| b.distance(c) == 1)
                .map(|(_, g)| g + step)
                .min()
            else {
                continue;
            };
            match best.iter_mut().find(|(b, _)| *b == c) {
                Some((_, g)) if *g <= via => {}
                Some((_, g)) => (*g, changed) = (via, true),
                None => {
                    best.push((c, via));
                    changed = true;
                }
            }
        }
        if !changed {
            return best;
        }
    }
}

#[test]
fn offset_and_axial_round_trip() {
    for y in -5..6 {
        for x in -5..6 {
            let c = Cell::new(x, y);
            assert_eq!(c.hex().cell(), c);
            assert_eq!(c.hex().q + c.hex().r + c.hex().s(), 0);
        }
    }
}

/// Odd-R 的鄰格在奇數行與偶數行不同，逐格寫死來對。
#[test]
fn six_neighbors_on_even_and_odd_rows() {
    let around = |c: Cell| Direction::ALL.map(|d| (c.step(d).x, c.step(d).y));
    // 順序是 E、NE、NW、W、SW、SE
    assert_eq!(
        around(Cell::new(5, 4)),
        [(6, 4), (5, 3), (4, 3), (4, 4), (4, 5), (5, 5)]
    );
    assert_eq!(
        around(Cell::new(5, 5)),
        [(6, 5), (6, 4), (5, 4), (4, 5), (5, 6), (6, 6)]
    );
}

#[test]
fn directions_and_distance() {
    let c = Cell::new(5, 5);
    for d in Direction::ALL {
        assert_eq!(c.step(d).step(d.opposite()), c);
        assert_eq!((d.steps_to(d), d.steps_to(d.opposite())), (0, 3));
        let far = (0..4).fold(c, |at, _| at.step(d));
        assert_eq!((c.distance(far), far.distance(c)), (4, 4));
    }
    assert_eq!(Direction::E.steps_to(Direction::Se), 1);
    assert_eq!(Direction::Ne.steps_to(Direction::Se), 2);
    // 兩步轉彎：E 再 SE 是距離 2，E 再 W 回到原地
    assert_eq!(c.distance(c.step(Direction::E).step(Direction::Se)), 2);
    assert_eq!(Cell::new(1, 7).distance(Cell::new(17, 7)), 16);
}

/// 與 tools/validate_data.py 的 march_cost 相同的四種適性、走關與封關。
#[test]
fn hulao_march_cost_matches_python_validator() {
    let (map, data) = (hulao(), formations());
    let gates = cells(&[(10, 7), (11, 7), (10, 13)]);
    let expected = [
        (TerrainType::Plain, 25, 38),
        (TerrainType::Mountain, 47, 49),
        (TerrainType::Water, 71, 71),
        (TerrainType::Hybrid, 25, 32),
    ];
    for (t, open, sealed) in expected {
        let q = MoveQuery::new(&map, &data.terrain_move_cost, t);
        let cost = |q: &MoveQuery| {
            find_path(q, &map.deploy_zones.attacker, map.main_castle())
                .unwrap()
                .cost
        };
        assert_eq!(
            (
                cost(&q),
                cost(&MoveQuery {
                    blocked: &gates,
                    ..q
                })
            ),
            (open, sealed),
            "{t:?}"
        );
    }
}

/// 12 陣型 × 8 地形：整張圖同一種地形時，當日最遠走 floor(機動 / 成本) 格。
#[test]
fn every_formation_on_every_terrain() {
    let data = formations();
    let chars = ["C", "P", ".", "=", "T", "^", "S", "~"];
    let start = Cell::new(30, 30);
    for (terrain, ch) in Terrain::ALL.into_iter().zip(chars) {
        let row = ch.repeat(61);
        let map = map(&vec![row.as_str(); 61]);
        for f in &data.formations {
            let q = MoveQuery::new(&map, &data.terrain_move_cost, f.terrain_type);
            let radius = match data.terrain_move_cost.row(terrain).get(f.terrain_type) {
                Some(cost) => f.mobility / cost,
                None => 0,
            };
            let reach = reachable(&q, start, f.mobility);
            assert_eq!(
                reach.cells().len() as u32,
                1 + 3 * radius * (radius + 1),
                "{terrain:?} {}",
                f.name_zh
            );
            assert!(reach.cells().keys().all(|c| c.distance(start) <= radius));
        }
    }
}

#[test]
fn path_is_contiguous_and_costs_add_up() {
    let (map, data) = (hulao(), formations());
    let q = MoveQuery::new(&map, &data.terrain_move_cost, TerrainType::Plain);
    let path = find_path(&q, &[Cell::new(17, 7)], map.main_castle()).unwrap();
    assert_eq!(path.cells.first(), Some(&Cell::new(17, 7)));
    assert_eq!(path.cells.last(), Some(&map.main_castle()));
    assert!(path.cells.windows(2).all(|p| p[0].distance(p[1]) == 1));
    let sum: u32 = path.cells[1..]
        .iter()
        .map(|c| q.enter_cost(*c).unwrap())
        .sum();
    assert_eq!(sum, path.cost);
}

/// 從虎牢關每個部署格到全圖每一格，A* 與每日可達格都要和暴力解一致。
#[test]
fn search_agrees_with_brute_force() {
    let (map, data) = (hulao(), formations());
    let blocked = cells(&[(10, 7), (12, 4), (5, 9), (6, 9)]);
    for t in TerrainType::ALL {
        for percent in [100, 150] {
            let q = MoveQuery {
                weather_percent: percent,
                blocked: &blocked,
                ..MoveQuery::new(&map, &data.terrain_move_cost, t)
            };
            let start = Cell::new(17, 9);
            let truth = brute_force(&q, start);
            for &(goal, cost) in &truth {
                assert_eq!(
                    find_path(&q, &[start], goal).unwrap().cost,
                    cost,
                    "{t:?} {goal:?}"
                );
            }
            let within: Vec<_> = truth.iter().filter(|(_, g)| *g <= 20).collect();
            let reach = reachable(&q, start, 20);
            assert_eq!(reach.cells().len(), within.len());
            assert!(within.iter().all(|(c, g)| reach.cells().get(c) == Some(g)));
        }
    }
}

#[test]
fn unreachable_and_out_of_map() {
    let data = formations();
    let walls = map(&["..^..", "..^..", "..^.."]);
    // 山地對水上型不可通行，整條山擋住
    let q = MoveQuery::new(&walls, &data.terrain_move_cost, TerrainType::Water);
    assert_eq!(find_path(&q, &[Cell::new(0, 1)], Cell::new(4, 1)), None);
    assert_eq!(find_path(&q, &[Cell::new(0, 1)], Cell::new(2, 1)), None);
    assert_eq!(find_path(&q, &[Cell::new(0, 1)], Cell::new(9, 9)), None);
    assert!(
        !reachable(&q, Cell::new(0, 1), 99)
            .cells()
            .contains_key(&Cell::new(2, 1))
    );
}

/// 剩餘點數不足就不能進入，也不能靠「至少走一格」硬進去。
#[test]
fn daily_points_must_cover_the_step() {
    let data = formations();
    let map = map(&["=^="]);
    let q = MoveQuery::new(&map, &data.terrain_move_cost, TerrainType::Plain);
    let reach = |points| reachable(&q, Cell::new(0, 0), points).cells().clone();
    assert_eq!(reach(4).len(), 1); // 山地要 5 點
    assert_eq!(reach(5).get(&Cell::new(1, 0)), Some(&5));
    assert_eq!(reach(5).len(), 2);
    assert_eq!(reach(6).get(&Cell::new(2, 0)), Some(&6));
}

/// 係數相乘後向上取整。110% 的 10 必須剛好是 11，浮點算會變 12。
#[test]
fn weather_multiplier_rounds_up_per_cell() {
    let data = formations();
    let map = map(&["=.T^S"]);
    let costs = |percent| {
        let q = MoveQuery {
            weather_percent: percent,
            ..MoveQuery::new(&map, &data.terrain_move_cost, TerrainType::Plain)
        };
        [0, 1, 2, 3, 4].map(|x| q.enter_cost(Cell::new(x, 0)).unwrap())
    };
    assert_eq!(costs(100), [1, 2, 4, 5, 5]);
    assert_eq!(costs(150), [2, 3, 6, 8, 8]);
    assert_eq!(costs(120), [2, 3, 5, 6, 6]);
}

#[test]
fn friends_can_be_crossed_but_not_occupied() {
    let data = formations();
    let map = map(&["====="]);
    let friends = cells(&[(1, 0), (4, 0)]);
    let q = MoveQuery {
        pass_only: &friends,
        ..MoveQuery::new(&map, &data.terrain_move_cost, TerrainType::Plain)
    };
    let start = Cell::new(0, 0);
    let reach = reachable(&q, start, 4);
    assert_eq!(
        reach.cells().keys().map(|c| c.x).collect::<Vec<_>>(),
        [0, 2, 3]
    );
    assert_eq!(reach.path_to(Cell::new(2, 0)).unwrap().cells.len(), 3);
    assert_eq!(reach.path_to(Cell::new(1, 0)), None);
    assert_eq!(find_path(&q, &[start], Cell::new(4, 0)), None);
    assert_eq!(find_path(&q, &[start], Cell::new(3, 0)).unwrap().cost, 3);
}

#[test]
fn enemies_block_and_control_zone_stops() {
    let data = formations();
    let map = map(&["======"]);
    let base = MoveQuery::new(&map, &data.terrain_move_cost, TerrainType::Plain);
    let xs = |q: &MoveQuery, start: i32| {
        reachable(q, Cell::new(start, 0), 9)
            .cells()
            .keys()
            .map(|c| c.x)
            .collect::<Vec<_>>()
    };
    let enemy = cells(&[(4, 0)]);
    assert_eq!(
        xs(
            &MoveQuery {
                blocked: &enemy,
                ..base
            },
            0
        ),
        [0, 1, 2, 3]
    );
    // 進入 (2,0) 後當日停止
    let zone = cells(&[(2, 0)]);
    assert_eq!(
        xs(
            &MoveQuery {
                stop: &zone,
                ..base
            },
            0
        ),
        [0, 1, 2]
    );
    // 從控制區內出發可以離開
    assert_eq!(
        xs(
            &MoveQuery {
                stop: &zone,
                ..base
            },
            2
        ),
        [0, 1, 2, 3, 4, 5]
    );
    // 必須停下的格子剛好站著友軍，等於進不去
    assert_eq!(
        xs(
            &MoveQuery {
                stop: &zone,
                pass_only: &zone,
                ..base
            },
            0
        ),
        [0, 1]
    );
    let q = MoveQuery {
        stop: &zone,
        pass_only: &zone,
        ..base
    };
    assert_eq!(find_path(&q, &[Cell::new(0, 0)], Cell::new(5, 0)), None);
    // 自己也被算進友軍時，起點仍可停留、可離開
    assert_eq!(xs(&q, 2), [0, 1, 2, 3, 4, 5]);
    let here = Cell::new(2, 0);
    assert_eq!(find_path(&q, &[here], here).unwrap().cost, 0);
    // 跨日行軍的總成本不受控制區影響
    let goal = Cell::new(5, 0);
    assert_eq!(
        find_path(
            &MoveQuery {
                stop: &zone,
                ..base
            },
            &[Cell::new(0, 0)],
            goal
        )
        .unwrap()
        .cost,
        5
    );
}

/// 平地上有很多條同成本的路；起點順序、重跑都不能改變選到的那一條。
#[test]
fn ties_are_broken_the_same_way() {
    let data = formations();
    let map = map(&["........"; 8]);
    let q = MoveQuery::new(&map, &data.terrain_move_cost, TerrainType::Plain);
    let goal = Cell::new(6, 6);
    let starts = [Cell::new(1, 1), Cell::new(0, 3), Cell::new(3, 0)];
    let path = find_path(&q, &starts, goal).unwrap();
    let mut reversed = starts;
    reversed.reverse();
    assert_eq!(find_path(&q, &reversed, goal).unwrap(), path);

    // 每一步的前一格，都是所有同成本前一格裡編號最小的；A* 與每日可達格選到同一條。
    let single = find_path(&q, &[Cell::new(1, 1)], goal).unwrap();
    assert_eq!(
        reachable(&q, Cell::new(1, 1), 99).path_to(goal).unwrap(),
        single
    );
    let xy: Vec<_> = single.cells.iter().map(|c| (c.x, c.y)).collect();
    assert_eq!(xy, TIE_PATH);
}

/// 展開順序不會剛好給出最小編號的地圖：平手時不更新前一格就會走 (3,1)。
#[test]
fn ties_prefer_the_smallest_previous_cell() {
    let data = formations();
    let map = map(&["=CT.C", "^~P=.", "=SC~="]);
    let q = MoveQuery::new(&map, &data.terrain_move_cost, TerrainType::Hybrid);
    let path = find_path(&q, &[Cell::new(4, 0)], Cell::new(0, 1)).unwrap();
    let xy: Vec<_> = path.cells.iter().map(|c| (c.x, c.y)).collect();
    assert_eq!(xy, [(4, 0), (3, 0), (2, 0), (1, 0), (0, 1)]);
}

#[test]
#[should_panic(expected = "weather_percent")]
fn zero_weather_multiplier_is_rejected() {
    let data = formations();
    let map = map(&["=="]);
    let q = MoveQuery {
        weather_percent: 0,
        ..MoveQuery::new(&map, &data.terrain_move_cost, TerrainType::Plain)
    };
    reachable(&q, Cell::new(0, 0), 5);
}

/// 由 Python 依同一條規則另外算出。
const TIE_PATH: [(i32, i32); 8] = [
    (1, 1),
    (2, 1),
    (3, 1),
    (4, 2),
    (4, 3),
    (5, 4),
    (5, 5),
    (6, 6),
];
