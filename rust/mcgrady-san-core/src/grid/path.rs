use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use super::{Cell, Direction};
use crate::data::{BattleMap, MoveCostRow, Terrain, TerrainTable, TerrainType};

/// 一次尋路的條件。同一組輸入永遠得到同一條路徑。
#[derive(Debug, Clone, Copy)]
pub struct MoveQuery<'a> {
    pub map: &'a BattleMap,
    pub costs: &'a TerrainTable<MoveCostRow>,
    pub terrain_type: TerrainType,
    /// 天候移動係數的百分比，100 是 1.0 倍，範圍 1 到 1000。
    /// 用整數是為了讓向上取整不受浮點誤差影響。
    pub weather_percent: u32,
    /// 不可進入的格子（敵軍）。
    pub blocked: &'a BTreeSet<Cell>,
    /// 可穿越但不可停留的格子（友軍）。
    pub pass_only: &'a BTreeSet<Cell>,
    /// 進入後當日必須停止的格子。
    pub stop: &'a BTreeSet<Cell>,
}

const NO_CELLS: &BTreeSet<Cell> = &BTreeSet::new();

impl<'a> MoveQuery<'a> {
    /// 天候係數 1.0、沒有任何部隊或控制區的條件。
    pub fn new(
        map: &'a BattleMap,
        costs: &'a TerrainTable<MoveCostRow>,
        terrain_type: TerrainType,
    ) -> Self {
        Self {
            map,
            costs,
            terrain_type,
            weather_percent: 100,
            blocked: NO_CELLS,
            pass_only: NO_CELLS,
            stop: NO_CELLS,
        }
    }

    fn terrain_cost(&self, terrain: Terrain) -> Option<u32> {
        // 係數 0 會讓成本變 0，同分規則就不成立；太大會溢位。
        assert!(
            (1..=1000).contains(&self.weather_percent),
            "weather_percent 超出 1..=1000：{}",
            self.weather_percent
        );
        let base = self.costs.row(terrain).get(self.terrain_type)?;
        Some((base * self.weather_percent).div_ceil(100))
    }

    /// 進入一格的成本；超出地圖、不可通行或進不去是 `None`。
    ///
    /// 必須停下、卻站著友軍不能停留的格子，等於進不去。
    pub fn enter_cost(&self, c: Cell) -> Option<u32> {
        let cost = self.terrain_cost(self.map.terrain(c)?)?;
        let trapped = self.stop.contains(&c) && self.pass_only.contains(&c);
        (!self.blocked.contains(&c) && !trapped).then_some(cost)
    }

    fn neighbors(&self, c: Cell) -> impl Iterator<Item = (Cell, u32)> + '_ {
        Direction::ALL.into_iter().filter_map(move |d| {
            let next = c.step(d);
            Some((next, self.enter_cost(next)?))
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    pub cost: u32,
    /// 從起點到終點，頭尾都包含。
    pub cells: Vec<Cell>,
}

/// 目前已知的最低成本與前一格。
///
/// 成本相同時取編號較小的前一格。因為每一步成本至少是 1，前一格一定比較早定案，
/// 所以結果和展開順序、起點順序都無關。
struct Frontier {
    best: Vec<Option<(u32, Option<usize>)>>,
}

impl Frontier {
    fn new(q: &MoveQuery) -> Self {
        Self {
            best: vec![None; q.map.cell_count()],
        }
    }

    fn cost(&self, i: usize) -> Option<u32> {
        self.best[i].map(|(cost, _)| cost)
    }

    /// 記下走法；成本有變低才回傳 `true`。
    fn relax(&mut self, i: usize, cost: u32, from: Option<usize>) -> bool {
        match self.best[i] {
            Some((old, _)) if old < cost => false,
            Some((old, prev)) if old == cost => {
                self.best[i] = Some((cost, prev.min(from)));
                false
            }
            _ => {
                self.best[i] = Some((cost, from));
                true
            }
        }
    }

    fn path(&self, map: &BattleMap, end: usize) -> Path {
        let mut cells = vec![map.cell_at(end)];
        let mut at = end;
        while let Some((_, Some(prev))) = self.best[at] {
            cells.push(map.cell_at(prev));
            at = prev;
        }
        cells.reverse();
        Path {
            cost: self.cost(end).expect("終點已到達"),
            cells,
        }
    }
}

/// 任一起點到 `goal` 的最低總成本路徑（A\*）；走不到，或終點不能停留時是 `None`。
///
/// 這是跨多日的行軍成本，不看每日點數：控制區讓行軍多花幾天，但不增加成本；
/// 友軍連成一長串、一天穿不過去時，也仍會回傳路徑。當日能走到哪裡用 [`reachable`]。
pub fn find_path(q: &MoveQuery, starts: &[Cell], goal: Cell) -> Option<Path> {
    let goal_index = q.map.index(goal)?;
    if q.pass_only.contains(&goal) && !starts.contains(&goal) {
        return None;
    }
    // 每一步至少要花的成本，讓估計值不會高估。
    let min_step = Terrain::ALL
        .into_iter()
        .filter_map(|t| q.terrain_cost(t))
        .min()?;
    let estimate = |c: Cell| c.distance(goal) * min_step;

    let mut frontier = Frontier::new(q);
    let mut queue = BinaryHeap::new();
    for &c in starts {
        if let Some(i) = q.map.index(c)
            && frontier.relax(i, 0, None)
        {
            queue.push(Reverse((estimate(c), 0, i)));
        }
    }
    // 排序是（估計總成本, 已花成本, 編號），同分時的取捨因此固定。
    while let Some(Reverse((_, cost, i))) = queue.pop() {
        if i == goal_index {
            return Some(frontier.path(q.map, i));
        }
        if frontier.cost(i) != Some(cost) {
            continue;
        }
        for (next, step) in q.neighbors(q.map.cell_at(i)) {
            let n = q.map.index(next).expect("鄰格已確認在地圖內");
            if frontier.relax(n, cost + step, Some(i)) {
                queue.push(Reverse((cost + step + estimate(next), cost + step, n)));
            }
        }
    }
    None
}

/// 當日可停留的格子，含起點。
pub struct Reach<'a> {
    map: &'a BattleMap,
    frontier: Frontier,
    costs: BTreeMap<Cell, u32>,
}

impl Reach<'_> {
    /// 可停留的格子與所需點數。
    pub fn cells(&self) -> &BTreeMap<Cell, u32> {
        &self.costs
    }

    pub fn path_to(&self, c: Cell) -> Option<Path> {
        self.costs.get(&c)?;
        Some(self.frontier.path(self.map, self.map.index(c)?))
    }
}

/// 一隊從 `start` 出發，用 `mobility` 點當日能走到哪裡（規則缺口 G4）。
///
/// 點數不足就不能進入。起點本身在控制區內仍可離開。
pub fn reachable<'a>(q: &MoveQuery<'a>, start: Cell, mobility: u32) -> Reach<'a> {
    let mut frontier = Frontier::new(q);
    let mut costs = BTreeMap::new();
    let mut queue = BinaryHeap::new();
    if let Some(i) = q.map.index(start) {
        frontier.relax(i, 0, None);
        queue.push(Reverse((0, i)));
    }
    while let Some(Reverse((cost, i))) = queue.pop() {
        if frontier.cost(i) != Some(cost) {
            continue;
        }
        let cell = q.map.cell_at(i);
        if cell == start || !q.pass_only.contains(&cell) {
            costs.insert(cell, cost);
        }
        if cell != start && q.stop.contains(&cell) {
            continue;
        }
        for (next, step) in q.neighbors(cell) {
            let n = q.map.index(next).expect("鄰格已確認在地圖內");
            if cost + step <= mobility && frontier.relax(n, cost + step, Some(i)) {
                queue.push(Reverse((cost + step, n)));
            }
        }
    }
    Reach {
        map: q.map,
        frontier,
        costs,
    }
}
