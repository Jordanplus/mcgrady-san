use serde::Deserialize;
use serde_json::Value;

use super::battle_rules::*;
use super::{LoadError, SchemaV1, parse};
use crate::grid::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum GridType {
    #[serde(rename = "hex_pointy_top")]
    HexPointyTop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum CoordSystem {
    #[serde(rename = "axial_cube_with_oddr_storage")]
    AxialCubeWithOddrStorage,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectionDef {
    pub id: usize,
    pub code: Direction,
    pub name_zh: String,
    pub dq: i32,
    pub dr: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattleConstants {
    pub grid_type: GridType,
    pub coord_system: CoordSystem,
    pub max_days: u32,
    pub directions: [DirectionDef; 6],
    pub direction_damage_multiplier: ByFacing<f64>,
    pub weathers: [Weather; 4],
    pub winds: [Direction; 6],
    pub max_troops_per_unit: u32,
    pub default_unranked_max_troops: u32,
    pub max_attack_units: usize,
    pub max_defend_units: usize,
    pub damage: DamageRules,
    pub turn: TurnRules,
    pub movement: MovementRules,
    pub archery: ArcheryRules,
    pub joint_attack: JointAttackRules,
    pub wounded: WoundedRules,
    pub morale: MoraleRules,
    pub supply: SupplyRules,
    pub weather: WeatherRules,
    pub fire: FireRules,
    /// 夜間自行暫定、還沒經使用者核可的鍵。不影響計算，只供晨報與過關檢查查看。
    pub provisional_keys: Vec<String>,
}

/// `constants.json`。1a 只用 `battle`，其餘區段只確認存在且是合法 JSON。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constants {
    pub schema_version: SchemaV1,
    pub battle: BattleConstants,
    pub strategic: Value,
    pub pk_wall_skills: Value,
    pub dynasty_harem: Value,
    pub fog_of_war: Value,
    pub seasonal_tactics: Value,
    pub replay_and_camera: Value,
    pub endgame: Value,
    pub game_modes: Value,
}

impl Constants {
    pub fn from_json(json: &str) -> Result<Self, LoadError> {
        let data: Self = parse(json)?;
        data.battle.turn.check()?;
        data.battle.weather.check()?;
        Ok(data)
    }
}
