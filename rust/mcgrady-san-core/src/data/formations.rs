use std::collections::BTreeSet;

use serde::{Deserialize, Deserializer, Serialize};

use super::battle_map::Terrain;
use super::{LoadError, SchemaV1, ensure, parse};

/// 移動成本到這個數字就當作不可通行（規則缺口 G4）。
const IMPASSABLE: u32 = 99;

/// 陣型的地形適性。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerrainType {
    Plain,
    Mountain,
    Water,
    Hybrid,
}

impl TerrainType {
    pub const ALL: [Self; 4] = [Self::Plain, Self::Mountain, Self::Water, Self::Hybrid];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FormationId {
    ZhuiXing,
    GouXing,
    JiXing,
    HeYi,
    YuLin,
    YanYue,
    FengShi,
    HengE,
    ChangShe,
    FangYuan,
    YanXing,
    ShuiZhen,
}

/// 每種地形各一列。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerrainTable<Row> {
    castle: Row,
    pass: Row,
    plain: Row,
    road: Row,
    forest: Row,
    mountain: Row,
    swamp: Row,
    water: Row,
}

impl<Row> TerrainTable<Row> {
    pub fn row(&self, terrain: Terrain) -> &Row {
        match terrain {
            Terrain::Castle => &self.castle,
            Terrain::Pass => &self.pass,
            Terrain::Plain => &self.plain,
            Terrain::Road => &self.road,
            Terrain::Forest => &self.forest,
            Terrain::Mountain => &self.mountain,
            Terrain::Swamp => &self.swamp,
            Terrain::Water => &self.water,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DefenseRow {
    plain: u32,
    mountain: u32,
    water: u32,
    hybrid: u32,
}

impl DefenseRow {
    pub fn get(&self, t: TerrainType) -> u32 {
        match t {
            TerrainType::Plain => self.plain,
            TerrainType::Mountain => self.mountain,
            TerrainType::Water => self.water,
            TerrainType::Hybrid => self.hybrid,
        }
    }
}

/// 進入一格的成本；`None` 是不可通行。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveCostRow {
    #[serde(deserialize_with = "move_cost")]
    plain: Option<u32>,
    #[serde(deserialize_with = "move_cost")]
    mountain: Option<u32>,
    #[serde(deserialize_with = "move_cost")]
    water: Option<u32>,
    #[serde(deserialize_with = "move_cost")]
    hybrid: Option<u32>,
}

impl MoveCostRow {
    pub fn get(&self, t: TerrainType) -> Option<u32> {
        match t {
            TerrainType::Plain => self.plain,
            TerrainType::Mountain => self.mountain,
            TerrainType::Water => self.water,
            TerrainType::Hybrid => self.hybrid,
        }
    }
}

fn move_cost<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    match u32::deserialize(d)? {
        0 => Err(serde::de::Error::custom("移動成本不可為 0")),
        c => Ok((c < IMPASSABLE).then_some(c)),
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormationFlags {
    pub can_joint_attack: bool,
    pub high_wounded_ratio: bool,
    pub wounded_ratio_bonus: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Formation {
    pub id: FormationId,
    pub grid_index: u32,
    pub name_zh: String,
    pub terrain_type: TerrainType,
    pub atk: u32,
    pub def: u32,
    pub bow_atk: u32,
    pub bow_def: u32,
    pub mobility: u32,
    pub range: u32,
    pub flags: FormationFlags,
    pub description_zh: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Formations {
    pub schema_version: SchemaV1,
    pub terrain_defense: TerrainTable<DefenseRow>,
    pub terrain_move_cost: TerrainTable<MoveCostRow>,
    pub formations: [Formation; 12],
}

impl Formations {
    pub fn from_json(json: &str) -> Result<Self, LoadError> {
        let data: Self = parse(json)?;
        let ids: BTreeSet<_> = data.formations.iter().map(|f| f.id).collect();
        ensure(ids.len() == data.formations.len(), || "陣型 id 重複".into())?;
        Ok(data)
    }

    pub fn get(&self, id: FormationId) -> &Formation {
        self.formations
            .iter()
            .find(|f| f.id == id)
            .expect("載入時已確認 12 種陣型齊全")
    }
}
