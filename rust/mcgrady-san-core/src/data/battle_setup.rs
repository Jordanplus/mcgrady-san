use std::collections::BTreeSet;

use serde::Deserialize;

use super::{FormationId, LoadError, SchemaV1, UnitClass, Weather, ensure, parse};
use crate::grid::{Cell, Direction};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitSetup {
    pub officer_id: String,
    pub troops: u32,
    pub unit_class: UnitClass,
    pub formation: FormationId,
    pub facing: Direction,
    pub cell: Cell,
    pub morale: u32,
    pub training: u32,
    pub is_commander: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SideSetup {
    pub food: u32,
    pub units: Vec<UnitSetup>,
}

/// 一場對戰的初始編制。武將、地圖與兵力上限由 `tools/validate_data.py` 對照其他檔案檢查。
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BattleSetup {
    pub schema_version: SchemaV1,
    pub id: String,
    pub name_zh: String,
    pub map_id: String,
    pub month: u32,
    pub initial_weather: Weather,
    /// 風吹去的方向；`None` 是由亂數種子抽。
    #[serde(deserialize_with = "Option::deserialize")]
    pub initial_wind: Option<Direction>,
    pub attacker: SideSetup,
    pub defender: SideSetup,
}

impl BattleSetup {
    pub fn from_json(json: &str) -> Result<Self, LoadError> {
        let data: Self = parse(json)?;
        let mut cells = BTreeSet::new();
        for (name, side) in [("attacker", &data.attacker), ("defender", &data.defender)] {
            let commanders = side.units.iter().filter(|u| u.is_commander).count();
            ensure(commanders == 1, || {
                format!("{name} 有 {commanders} 位總大將，應為 1")
            })?;
            for u in &side.units {
                ensure(cells.insert(u.cell), || {
                    format!("({}, {}) 有兩隊以上", u.cell.x, u.cell.y)
                })?;
            }
        }
        Ok(data)
    }
}
