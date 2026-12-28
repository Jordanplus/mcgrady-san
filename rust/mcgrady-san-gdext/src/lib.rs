//! Godot 橋接層。只轉換格式，不放任何規則；資料一律用 JSON 字串進出。

use godot::prelude::*;
use mcgrady_san_core::battle::{Battle, Command};
use mcgrady_san_core::data::{BattleMap, BattleSetup, Constants, Formations, Officers};
use serde::Serialize;

struct McgradySanExtension;

#[gdextension]
unsafe impl ExtensionLibrary for McgradySanExtension {}

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
struct BridgeProbe {}

#[godot_api]
impl BridgeProbe {
    #[func]
    fn probe_text() -> GString {
        GString::from("mcgrady-san bridge ok")
    }
}

/// 一場戰鬥。`reachable` 與 `send` 回傳 `{"Ok": …}` 或 `{"Err": "原因"}`。
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
struct BattleBridge {
    battle: Battle,
}

#[godot_api]
impl BattleBridge {
    /// 參數是各資料檔的內容。資料有錯時印出原因並回傳 `null`。
    #[func]
    fn create(
        constants: GString,
        formations: GString,
        officers: GString,
        map: GString,
        setup: GString,
    ) -> Option<Gd<Self>> {
        match start(&constants, &formations, &officers, &map, &setup) {
            Ok(battle) => Some(Gd::from_object(Self { battle })),
            Err(e) => {
                godot_error!("戰鬥無法開始：{e}");
                None
            }
        }
    }

    #[func]
    fn snapshot(&self) -> GString {
        to_json(&self.battle.snapshot())
    }

    #[func]
    fn reachable(&self, unit: i64) -> GString {
        // 負數轉不成編號，交給 core 當作不存在的部隊。
        let unit = usize::try_from(unit).unwrap_or(usize::MAX);
        to_json(&self.battle.reachable(unit).map_err(|e| e.to_string()))
    }

    #[func]
    fn send(&mut self, command: GString) -> GString {
        let result = serde_json::from_str::<Command>(&command.to_string())
            .map_err(|e| format!("指令格式不符：{e}"))
            .and_then(|c| self.battle.apply(c).map_err(|e| e.to_string()));
        to_json(&result)
    }
}

fn start(
    constants: &GString,
    formations: &GString,
    officers: &GString,
    map: &GString,
    setup: &GString,
) -> Result<Battle, String> {
    Battle::new(
        Constants::from_json(&constants.to_string()).map_err(|e| format!("constants：{e}"))?,
        Formations::from_json(&formations.to_string()).map_err(|e| format!("formations：{e}"))?,
        &Officers::from_json(&officers.to_string()).map_err(|e| format!("officers：{e}"))?,
        BattleMap::from_json(&map.to_string()).map_err(|e| format!("map：{e}"))?,
        BattleSetup::from_json(&setup.to_string()).map_err(|e| format!("setup：{e}"))?,
    )
    .map_err(|e| e.to_string())
}

fn to_json(value: &impl Serialize) -> GString {
    GString::from(&serde_json::to_string(value).expect("狀態型別都能轉成 JSON"))
}
