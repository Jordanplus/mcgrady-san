//! Godot 橋接層。目前只有探針，用來確認動態庫能被載入。

use godot::prelude::*;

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
