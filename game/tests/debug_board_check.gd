extends SceneTree
## 2D 棋盤驗證：載入場景，用滑鼠事件實際選取與移動。由 tools/check.sh 以不開視窗的方式執行。
## 加 `-- --shot=<png 路徑>` 並開視窗執行時，另外存一張選取張飛後的畫面。

var board: Node2D
var checks := 0
var failed := 0


func _initialize() -> void:
	_run()


func _run() -> void:
	board = load("res://scenes/debug_board/debug_board.tscn").instantiate()
	root.add_child(board)
	await process_frame
	await process_frame

	_expect("格子數", board.state.map.terrain.size(), 320)
	_expect("部隊數", board.state.units.size(), 10)
	_expect("開場沒有選取", board.selected, -1)
	for cell: Vector2i in [Vector2i(0, 0), Vector2i(19, 15), Vector2i(17, 5)]:
		_expect("格子與座標互換 %s" % cell, board.cell_at(board.center(cell)), cell)
	_expect("棋盤外", board.cell_at(Vector2(5, 5)), Vector2i(-1, -1))
	_check_directions(Vector2i(5, 4), {"E": [6, 4], "NE": [5, 3], "NW": [4, 3], "W": [4, 4], "SW": [4, 5], "SE": [5, 5]})
	_check_directions(Vector2i(5, 5), {"E": [6, 5], "NE": [6, 4], "NW": [5, 4], "W": [4, 5], "SW": [5, 6], "SE": [6, 6]})

	# 張飛在 (17, 5)，鋒矢 18 點；西邊鄰格 (16, 5) 是平地 2 點，友軍張角在 (18, 6)。
	await _click(Vector2i(17, 5))
	_expect("選到張飛", board.state.units[board.selected].name_zh, "張飛")
	_expect("西邊鄰格 2 點", board.reach.get(Vector2i(16, 5)), 2)
	_expect("友軍的格子不能停", board.reach.has(Vector2i(18, 6)), false)
	_expect("主城太遠", board.reach.has(Vector2i(1, 7)), false)
	await _shot()

	await _click(Vector2i(1, 7))
	_expect("走不到就留在原地", board.unit_at(Vector2i(17, 5)), 0)
	_expect("畫面顯示原因", board.message, "今天走不到那一格")

	await _click(Vector2i(16, 5))
	_expect("移動後在新格子", board.unit_at(Vector2i(16, 5)), 0)
	_expect("原本的格子空了", board.unit_at(Vector2i(17, 5)), -1)
	_expect("標記為已移動", board.state.units[0].moved, true)
	_expect("不能再走", board.reach.size(), 0)
	await _click(Vector2i(15, 5))
	_expect("第二次移動被擋", board.unit_at(Vector2i(16, 5)), 0)
	_expect("顯示已移動過", board.message, "這支部隊今天已經移動過")

	await _click(Vector2i(2, 6))
	_expect("改選呂布", board.state.units[board.selected].name_zh, "呂布")
	await _click(Vector2i(2, 6), MOUSE_BUTTON_RIGHT)
	_expect("右鍵取消", board.selected, -1)

	var key := InputEventKey.new()
	key.keycode = KEY_R
	key.pressed = true
	root.push_input(key, true)
	await process_frame
	_expect("R 重新開始", board.unit_at(Vector2i(17, 5)), 0)

	if failed == 0:
		print("DEBUG_BOARD PASS %d 項" % checks)
	quit(1 if failed else 0)


## 朝向箭頭要指著真正的鄰格，而且往那個方向點到快出格為止都還算本格。
func _check_directions(cell: Vector2i, neighbours: Dictionary) -> void:
	for code: String in neighbours:
		var to := Vector2i(neighbours[code][0], neighbours[code][1])
		var step: Vector2 = board.center(to) - board.center(cell)
		var arrow := Vector2.from_angle(deg_to_rad(board.FACING[code]))
		_expect("%s 的 %s 箭頭" % [cell, code], step.normalized().is_equal_approx(arrow), true)
		_expect("%s 的 %s 側邊緣" % [cell, code], board.cell_at(board.center(cell) + step * 0.45), cell)


func _click(cell: Vector2i, button := MOUSE_BUTTON_LEFT) -> void:
	var event := InputEventMouseButton.new()
	event.button_index = button
	event.pressed = true
	event.position = board.center(cell)
	root.push_input(event, true)
	await process_frame


func _expect(what: String, got: Variant, wanted: Variant) -> void:
	checks += 1
	if got != wanted:
		failed += 1
		printerr("DEBUG_BOARD FAIL %s：預期 %s，得到 %s" % [what, wanted, got])


func _shot() -> void:
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--shot="):
			await RenderingServer.frame_post_draw
			root.get_texture().get_image().save_png(arg.trim_prefix("--shot="))
