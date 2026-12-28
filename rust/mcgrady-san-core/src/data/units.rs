use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{LoadError, SchemaV1, ensure, parse};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitClass {
    Infantry,
    Cavalry,
    Archer,
    Navy,
}

/// 每個兵科各一格。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByClass<T> {
    infantry: T,
    cavalry: T,
    archer: T,
    navy: T,
}

impl<T> ByClass<T> {
    pub fn get(&self, class: UnitClass) -> &T {
        match class {
            UnitClass::Infantry => &self.infantry,
            UnitClass::Cavalry => &self.cavalry,
            UnitClass::Archer => &self.archer,
            UnitClass::Navy => &self.navy,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaseUnit {
    pub id: UnitClass,
    pub name_zh: String,
    pub visual_model_tag: String,
    pub description_zh: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Units {
    pub schema_version: SchemaV1,
    /// 外層是攻方兵科，內層是守方兵科。
    pub class_matchup_matrix: ByClass<ByClass<f64>>,
    pub base_units: [BaseUnit; 4],
    /// 地域精銳兵種 1a 不用，只確認是合法 JSON。
    pub elite_units: Vec<Value>,
}

impl Units {
    pub fn from_json(json: &str) -> Result<Self, LoadError> {
        let data: Self = parse(json)?;
        let ids: BTreeSet<_> = data.base_units.iter().map(|u| u.id).collect();
        ensure(ids.len() == data.base_units.len(), || {
            "基礎兵科 id 重複".into()
        })?;
        Ok(data)
    }

    pub fn matchup(&self, attacker: UnitClass, defender: UnitClass) -> f64 {
        *self.class_matchup_matrix.get(attacker).get(defender)
    }
}
