use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::battle_rules::Side;
use super::constants::GridType;
use super::{LoadError, SchemaV1, ensure, parse};
use crate::grid::Cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Terrain {
    Castle,
    Pass,
    Plain,
    Road,
    Forest,
    Mountain,
    Swamp,
    Water,
}

impl Terrain {
    pub const ALL: [Self; 8] = [
        Self::Castle,
        Self::Pass,
        Self::Plain,
        Self::Road,
        Self::Forest,
        Self::Mountain,
        Self::Swamp,
        Self::Water,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StructureKind {
    MainCastle,
    Gate,
    Granary,
    Pass,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Structure {
    #[serde(rename = "type")]
    pub kind: StructureKind,
    /// 只有糧庫有，載入時檢查（R-Q2）。
    pub side: Option<Side>,
    pub x: i32,
    pub y: i32,
    pub label_zh: String,
}

impl Structure {
    pub fn cell(&self) -> Cell {
        Cell::new(self.x, self.y)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeployZones {
    pub attacker: Vec<Cell>,
    pub defender: Vec<Cell>,
}

#[derive(Deserialize)]
enum StorageLayout {
    #[serde(rename = "odd_r_offset")]
    OddR,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBattleMap {
    #[serde(rename = "schema_version")]
    _schema_version: SchemaV1,
    id: String,
    name_zh: String,
    #[serde(rename = "grid_type")]
    _grid_type: GridType,
    #[serde(rename = "storage_layout")]
    _storage_layout: StorageLayout,
    width: usize,
    height: usize,
    legend: BTreeMap<char, Terrain>,
    rows: Vec<String>,
    structures: Vec<Structure>,
    deploy_zones: DeployZones,
}

/// Pointy-Top、Odd-R 儲存的六邊形戰場。
#[derive(Debug, Clone)]
pub struct BattleMap {
    pub id: String,
    pub name_zh: String,
    pub structures: Vec<Structure>,
    pub deploy_zones: DeployZones,
    width: usize,
    height: usize,
    terrain: Vec<Terrain>,
}

impl BattleMap {
    pub fn from_json(json: &str) -> Result<Self, LoadError> {
        let raw: RawBattleMap = parse(json)?;
        ensure(raw.width > 0, || "width 不可為 0".into())?;
        ensure(raw.rows.len() == raw.height, || {
            format!("rows 有 {} 行，height 是 {}", raw.rows.len(), raw.height)
        })?;
        let mut terrain = Vec::new();
        for (y, row) in raw.rows.iter().enumerate() {
            ensure(row.chars().count() == raw.width, || {
                format!("第 {y} 行長度不是 {}", raw.width)
            })?;
            for c in row.chars() {
                terrain.push(*raw.legend.get(&c).ok_or_else(|| {
                    LoadError::Invalid(format!("第 {y} 行有未定義的地形字元 {c:?}"))
                })?);
            }
        }
        let map = Self {
            id: raw.id,
            name_zh: raw.name_zh,
            structures: raw.structures,
            deploy_zones: raw.deploy_zones,
            width: raw.width,
            height: raw.height,
            terrain,
        };
        let zones = &map.deploy_zones;
        let cells = map.structures.iter().map(Structure::cell);
        for c in cells.chain(zones.attacker.iter().chain(&zones.defender).copied()) {
            ensure(map.contains(c), || format!("({}, {}) 超出地圖", c.x, c.y))?;
        }
        let castles = map
            .structures
            .iter()
            .filter(|s| s.kind == StructureKind::MainCastle);
        ensure(castles.count() == 1, || "main_castle 必須剛好 1 座".into())?;
        for s in &map.structures {
            let granary = s.kind == StructureKind::Granary;
            ensure(s.side.is_some() || !granary, || {
                format!("糧庫 ({}, {}) missing field `side`", s.x, s.y)
            })?;
            ensure(s.side.is_none() || granary, || {
                format!("({}, {}) 不是糧庫，unknown field `side`", s.x, s.y)
            })?;
        }
        Ok(map)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn contains(&self, c: Cell) -> bool {
        self.index(c).is_some()
    }

    pub fn terrain(&self, c: Cell) -> Option<Terrain> {
        self.index(c).map(|i| self.terrain[i])
    }

    /// 全圖地形，由左到右、由上到下。
    pub fn terrain_cells(&self) -> &[Terrain] {
        &self.terrain
    }

    pub fn main_castle(&self) -> Cell {
        self.structures
            .iter()
            .find(|s| s.kind == StructureKind::MainCastle)
            .expect("載入時已確認有主城")
            .cell()
    }

    /// 由左到右、由上到下的編號；超出地圖是 `None`。
    pub(crate) fn index(&self, c: Cell) -> Option<usize> {
        let x = usize::try_from(c.x).ok().filter(|x| *x < self.width)?;
        let y = usize::try_from(c.y).ok().filter(|y| *y < self.height)?;
        Some(y * self.width + x)
    }

    pub(crate) fn cell_at(&self, index: usize) -> Cell {
        Cell::new((index % self.width) as i32, (index / self.width) as i32)
    }

    pub(crate) fn cell_count(&self) -> usize {
        self.terrain.len()
    }
}
