//! 一場戰鬥的狀態。只有這裡能改狀態；外面讀快照、送指令。
//!
//! 目前只有移動（`P1-10a`）：沒有回合先後與日數，每隊只能移動一次，朝向不變。

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::data::{
    BattleMap, BattleSetup, Constants, FormationId, Formations, LoadError, MovementRules, Officers,
    Side, Structure, Terrain, UnitClass, Weather,
};
use crate::grid::{Cell, Direction, MoveQuery, reachable};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unit {
    pub side: Side,
    pub officer_id: String,
    pub name_zh: String,
    pub is_commander: bool,
    pub unit_class: UnitClass,
    pub troops: u32,
    pub morale: u32,
    pub formation: FormationId,
    pub facing: Direction,
    pub cell: Cell,
    /// 今天已經移動過。
    pub moved: bool,
}

/// 玩家或 AI 下的指令，同時是日後重播日誌的格式（規則缺口 G38）。
///
/// `unit` 是部隊編號：攻方在前、守方在後，各照編制檔的順序，整場不變。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Move { unit: usize, to: Cell },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandError {
    NoSuchUnit,
    AlreadyMoved,
    OutOfReach,
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoSuchUnit => "沒有這支部隊",
            Self::AlreadyMoved => "這支部隊今天已經移動過",
            Self::OutOfReach => "今天走不到那一格",
        })
    }
}

impl std::error::Error for CommandError {}

#[derive(Debug, Serialize)]
pub struct Snapshot<'a> {
    pub map: MapView<'a>,
    /// 位置就是部隊編號。
    pub units: Vec<UnitView<'a>>,
}

#[derive(Debug, Serialize)]
pub struct MapView<'a> {
    pub name_zh: &'a str,
    pub width: usize,
    pub height: usize,
    /// 由左到右、由上到下。
    pub terrain: &'a [Terrain],
    pub structures: &'a [Structure],
}

#[derive(Debug, Serialize)]
pub struct UnitView<'a> {
    #[serde(flatten)]
    pub unit: &'a Unit,
    pub formation_zh: &'a str,
    pub mobility: u32,
}

/// 當日可以走到的一格。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ReachCell {
    pub cell: Cell,
    pub cost: u32,
}

#[derive(Debug)]
pub struct Battle {
    map: BattleMap,
    formations: Formations,
    movement: MovementRules,
    weather: Weather,
    units: Vec<Unit>,
}

impl Battle {
    pub fn new(
        constants: Constants,
        formations: Formations,
        officers: &Officers,
        map: BattleMap,
        setup: BattleSetup,
    ) -> Result<Self, LoadError> {
        if setup.map_id != map.id {
            return Err(LoadError::Invalid(format!(
                "編制檔要用地圖 {}，拿到的是 {}",
                setup.map_id, map.id
            )));
        }
        let sides = [
            (Side::Attacker, setup.attacker),
            (Side::Defender, setup.defender),
        ];
        let mut units = Vec::new();
        for (side, u) in sides
            .into_iter()
            .flat_map(|(side, s)| s.units.into_iter().map(move |u| (side, u)))
        {
            let officer = officers.officers.iter().find(|o| o.id == u.officer_id);
            let officer = officer
                .ok_or_else(|| LoadError::Invalid(format!("武將檔沒有 {}", u.officer_id)))?;
            if !map.contains(u.cell) {
                return Err(LoadError::Invalid(format!(
                    "{} 的位置 ({}, {}) 超出地圖",
                    u.officer_id, u.cell.x, u.cell.y
                )));
            }
            units.push(Unit {
                side,
                name_zh: officer.name_zh.clone(),
                officer_id: u.officer_id,
                is_commander: u.is_commander,
                unit_class: u.unit_class,
                troops: u.troops,
                morale: u.morale,
                formation: u.formation,
                facing: u.facing,
                cell: u.cell,
                moved: false,
            });
        }
        Ok(Self {
            map,
            formations,
            movement: constants.battle.movement,
            weather: setup.initial_weather,
            units,
        })
    }

    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    pub fn snapshot(&self) -> Snapshot<'_> {
        Snapshot {
            map: MapView {
                name_zh: &self.map.name_zh,
                width: self.map.width(),
                height: self.map.height(),
                terrain: self.map.terrain_cells(),
                structures: &self.map.structures,
            },
            units: self
                .units
                .iter()
                .map(|unit| {
                    let formation = self.formations.get(unit.formation);
                    UnitView {
                        unit,
                        formation_zh: &formation.name_zh,
                        mobility: formation.mobility,
                    }
                })
                .collect(),
        }
    }

    /// 這支部隊現在可以移動到的格子，不含原地；已經移動過就是空的。
    pub fn reachable(&self, unit: usize) -> Result<Vec<ReachCell>, CommandError> {
        let mover = self.units.get(unit).ok_or(CommandError::NoSuchUnit)?;
        if mover.moved {
            return Ok(Vec::new());
        }
        let (friends, enemies): (Vec<_>, Vec<_>) =
            self.units.iter().partition(|u| u.side == mover.side);
        let friends: BTreeSet<_> = friends.iter().map(|u| u.cell).collect();
        let enemies: BTreeSet<_> = enemies.iter().map(|u| u.cell).collect();
        let mut stop = BTreeSet::new();
        if self.movement.zoc_enabled {
            for c in &enemies {
                stop.extend(Direction::ALL.map(|d| c.step(d)));
            }
        }
        let formation = self.formations.get(mover.formation);
        let query = MoveQuery {
            weather_percent: *self.movement.weather_cost_percent.get(self.weather),
            blocked: &enemies,
            pass_only: &friends,
            stop: &stop,
            ..MoveQuery::new(
                &self.map,
                &self.formations.terrain_move_cost,
                formation.terrain_type,
            )
        };
        let reach = reachable(&query, mover.cell, formation.mobility);
        Ok(reach
            .cells()
            .iter()
            .filter(|(cell, _)| **cell != mover.cell)
            .map(|(&cell, &cost)| ReachCell { cell, cost })
            .collect())
    }

    /// 執行指令；不合規則就回傳錯誤，狀態完全不變。
    pub fn apply(&mut self, command: Command) -> Result<(), CommandError> {
        match command {
            Command::Move { unit, to } => {
                let reach = self.reachable(unit)?;
                if self.units[unit].moved {
                    return Err(CommandError::AlreadyMoved);
                }
                if !reach.iter().any(|r| r.cell == to) {
                    return Err(CommandError::OutOfReach);
                }
                self.units[unit].cell = to;
                self.units[unit].moved = true;
                Ok(())
            }
        }
    }
}
