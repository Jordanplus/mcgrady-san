extends SceneTree
## 橋接探針：確認 Rust 動態庫能載入並呼叫。由 tools/check.sh 以不開視窗的方式執行。

const EXPECTED := "mcgrady-san bridge ok"


func _init() -> void:
	var got: Variant = null
	if ClassDB.class_exists("BridgeProbe"):
		got = ClassDB.class_call_static("BridgeProbe", "probe_text")
	if got == EXPECTED:
		print("BRIDGE_PROBE PASS")
		quit(0)
	else:
		printerr("BRIDGE_PROBE FAIL 預期 %s，得到 %s" % [EXPECTED, got])
		quit(1)
