//! `data/` 的強型別。欄位以這裡的型別為準：多一個、少一個或拼錯都會載入失敗
//! （例外是 `ranks.json` 的 `verified_in_video`，可省略）。
//!
//! 數值範圍（例如除數不可為 0）與「物件寫成依序排列的陣列」這裡不擋，
//! 要靠 `tools/validate_data.py` 的 schema。
//!
//! 只涵蓋 Phase 1a 用得到的檔案與區段。載入函式吃字串，不碰檔案系統。

mod battle_map;
mod battle_rules;
mod battle_setup;
mod constants;
mod formations;
mod officers;
mod ranks;
mod units;

use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};

pub use battle_map::{BattleMap, DeployZones, Structure, StructureKind, Terrain};
pub use battle_rules::{
    ArcheryRules, ByFacing, ByWeather, DamageRules, DayEndStep, FireRules, JointAttackRules,
    MoraleRules, MovementRules, Side, SupplyRules, TurnRules, Weather, WeatherRules, WindChange,
    WoundedRules,
};
pub use battle_setup::{BattleSetup, SideSetup, UnitSetup};
pub use constants::{BattleConstants, Constants, CoordSystem, DirectionDef, GridType};
pub use formations::{
    DefenseRow, Formation, FormationFlags, FormationId, Formations, MoveCostRow, TerrainTable,
    TerrainType,
};
pub use officers::{AgeStage, ArtProfile, Gender, Officer, Officers, SkillUnlock, Stats};
pub use ranks::{FameBand, GeneralRank, Ranks};
pub use units::{BaseUnit, ByClass, UnitClass, Units};

#[derive(Debug)]
pub enum LoadError {
    /// 不是合法 JSON，或欄位與型別不符。
    Json(serde_json::Error),
    /// 欄位都對，但內容自相矛盾。
    Invalid(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(e) => write!(f, "JSON 格式不符：{e}"),
            Self::Invalid(msg) => write!(f, "資料內容不符：{msg}"),
        }
    }
}

impl std::error::Error for LoadError {}

impl From<serde_json::Error> for LoadError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

fn parse<T: DeserializeOwned>(json: &str) -> Result<T, LoadError> {
    Ok(serde_json::from_str(json)?)
}

fn ensure(ok: bool, msg: impl FnOnce() -> String) -> Result<(), LoadError> {
    if ok {
        Ok(())
    } else {
        Err(LoadError::Invalid(msg()))
    }
}

/// 資料檔的 `schema_version`，目前只認得 1。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchemaV1;

impl<'de> Deserialize<'de> for SchemaV1 {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match u32::deserialize(d)? {
            1 => Ok(Self),
            v => Err(serde::de::Error::custom(format!(
                "不支援的 schema_version：{v}"
            ))),
        }
    }
}
