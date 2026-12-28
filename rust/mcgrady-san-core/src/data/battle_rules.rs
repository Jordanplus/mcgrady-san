//! `constants.json` 的 `battle` 底下各規則區段。每個鍵的意思見 `docs/BATTLE_RULES_1A.md`。
//!
//! 百分比、千分比與扣減量是整數，取整才不受浮點誤差影響；只有傷害倍率用 `f64`。

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{LoadError, Terrain, ensure};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weather {
    Sunny,
    Cloudy,
    Rain,
    Storm,
}

impl Weather {
    pub const ALL: [Self; 4] = [Self::Sunny, Self::Cloudy, Self::Rain, Self::Storm];
}

/// 每種天候各一格。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByWeather<T> {
    sunny: T,
    cloudy: T,
    rain: T,
    storm: T,
}

impl<T> ByWeather<T> {
    pub fn get(&self, weather: Weather) -> &T {
        match weather {
            Weather::Sunny => &self.sunny,
            Weather::Cloudy => &self.cloudy,
            Weather::Rain => &self.rain,
            Weather::Storm => &self.storm,
        }
    }
}

/// 方向等級各一格：正面、前側、後側、背面。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByFacing<T> {
    pub front: T,
    pub front_flank: T,
    pub rear_flank: T,
    pub rear: T,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Attacker,
    Defender,
}

/// 日末結算的步驟。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DayEndStep {
    Fire,
    Weather,
    Supply,
    Wounded,
    Rout,
    Victory,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DamageRules {
    pub troops_exponent: f64,
    pub lea_war_base: f64,
    pub lea_war_divisor: f64,
    pub training_morale_base: f64,
    pub training_morale_divisor: f64,
    pub lead_def_base: f64,
    pub lead_def_divisor: f64,
    pub random_permille_min: u32,
    pub random_permille_max: u32,
    pub overall_multiplier: f64,
    pub min_damage: u32,
    pub counter_ratio: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnRules {
    pub first_side: Side,
    pub day_end_order: [DayEndStep; 6],
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovementRules {
    pub weather_cost_percent: ByWeather<u32>,
    pub zoc_enabled: bool,
    /// 目前沒有人讀：值固定 100，尋路還沒有這個參數。
    pub zoc_cost_percent: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArcheryRules {
    pub min_range: u32,
    pub rain_damage_multiplier: f64,
    pub blocked_weathers: Vec<Weather>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JointAttackRules {
    pub bonus_per_helper: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WoundedRules {
    pub base_percent: u32,
    pub recovery_percent: u32,
    pub stronghold_recovery_percent: u32,
    pub stronghold_terrains: Vec<Terrain>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoraleRules {
    pub max: u32,
    pub melee_loss: ByFacing<u32>,
    pub archery_loss: u32,
    pub destroy_enemy_gain: u32,
    pub ally_destroyed_loss: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupplyRules {
    pub troops_per_food: u32,
    pub granary_loss_percent: u32,
    pub starvation_morale_loss: u32,
    pub starvation_troop_loss_percent: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindChange {
    pub keep: u32,
    pub clockwise: u32,
    pub counterclockwise: u32,
    pub reroll: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeatherRules {
    /// 外層是今天，內層是明天。
    pub transition_percent: ByWeather<ByWeather<u32>>,
    pub wind_change_percent: WindChange,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FireRules {
    pub ignite_int_divisor: u32,
    pub burnable_terrains: Vec<Terrain>,
    pub suppressed_by: Vec<Weather>,
    pub spread_downwind_percent: u32,
    pub spread_downwind_forest_percent: u32,
    pub spread_side_percent: u32,
    pub burn_troop_loss_percent: u32,
    pub burn_morale_loss: u32,
    pub max_age_days: u32,
}

impl TurnRules {
    pub(super) fn check(&self) -> Result<(), LoadError> {
        let steps: BTreeSet<_> = self.day_end_order.iter().collect();
        ensure(steps.len() == self.day_end_order.len(), || {
            "day_end_order 有重複的步驟".into()
        })
    }
}

impl WeatherRules {
    pub(super) fn check(&self) -> Result<(), LoadError> {
        for today in Weather::ALL {
            let row = self.transition_percent.get(today);
            let sum: u64 = Weather::ALL.iter().map(|w| u64::from(*row.get(*w))).sum();
            ensure(sum == 100, || {
                format!("{today:?} 的天候轉移機率總和是 {sum}，應為 100")
            })?;
        }
        let w = &self.wind_change_percent;
        let sum: u64 = [w.keep, w.clockwise, w.counterclockwise, w.reroll]
            .map(u64::from)
            .iter()
            .sum();
        ensure(sum == 100, || format!("風向變化機率總和是 {sum}，應為 100"))
    }
}
