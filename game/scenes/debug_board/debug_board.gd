extends Node2D
## 2D 除錯棋盤：看盤面、選一隊、移動。規則都在 Rust，這裡只畫圖與轉送點擊。

const SETUP := "battle_setups/hulao_mvp.json"
const MAP := "battle_maps/hulao_luoyang_mvp.json"

const HEX_SIZE := 42.0
const ORIGIN := Vector2(50, 60)
const PANEL_X := 1560.0
const TERRAIN := {
	"castle": ["主城", Color("8c6bb1")],
	"pass": ["關隘", Color("c2703d")],
	"plain": ["平地", Color("b9c98a")],
	"road": ["道路", Color("dccb9b")],
	"forest": ["森林", Color("5f8f4e")],
	"mountain": ["山地", Color("8d8377")],
	"swamp": ["沼澤", Color("7d9a8c")],
	"water": ["水域", Color("6fa3cc")],
}
const SIDE := {
	"attacker": ["攻方", Color("a4262c")],
	"defender": ["守方", Color("1f4e8c")],
}
const CLASS_ZH := {"infantry": "步兵", "cavalry": "騎兵", "archer": "弓兵", "navy": "水軍"}
## 朝向在畫面上的角度（度，順時針為正）。
const FACING := {"E": 0, "SE": 60, "SW": 120, "W": 180, "NW": 240, "NE": 300}

var battle: BattleBridge
var state: Dictionary
var selected := -1
## 選取部隊的可走格：Vector2i -> 移動點數。
var reach := {}
var message := ""


func _ready() -> void:
	restart()


func restart() -> void:
	battle = BattleBridge.create(
		_read("rules/constants.json"),
		_read("rules/formations.json"),
		_read("officers/sample_officers.json"),
		_read(MAP),
		_read(SETUP),
	)
	if battle == null:
		message = "資料載入失敗，原因在主控台；修好後按 R"
		queue_redraw()
		return
	state = JSON.parse_string(battle.snapshot())
	message = "點一支部隊開始"
	_select(-1)


func _read(path: String) -> String:
	var text := FileAccess.get_file_as_string("res://../data/" + path)
	if FileAccess.get_open_error() != OK:
		push_error("讀不到 data/%s" % path)
	return text


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and event.keycode == KEY_R:
		restart()
	elif battle != null and event is InputEventMouseButton and event.pressed:
		if event.button_index == MOUSE_BUTTON_LEFT:
			_click(cell_at(event.position))
		elif event.button_index == MOUSE_BUTTON_RIGHT:
			message = "已取消選取"
			_select(-1)


func _click(cell: Vector2i) -> void:
	var clicked := unit_at(cell)
	if clicked >= 0:
		message = "今天已經移動過" if state.units[clicked].moved else "點亮起的格子移動"
		_select(clicked)
	elif selected >= 0 and cell.x >= 0:
		var command := {"move": {"unit": selected, "to": [cell.x, cell.y]}}
		var result: Dictionary = JSON.parse_string(battle.send(JSON.stringify(command)))
		message = result.get("Err", "移動完成")
		state = JSON.parse_string(battle.snapshot())
		_select(selected)


func _select(unit: int) -> void:
	selected = unit
	reach = {}
	if unit >= 0:
		var result: Dictionary = JSON.parse_string(battle.reachable(unit))
		for r in result["Ok"]:
			reach[Vector2i(r.cell[0], r.cell[1])] = int(r.cost)
	queue_redraw()


func unit_at(cell: Vector2i) -> int:
	for i in state.units.size():
		if _unit_cell(i) == cell:
			return i
	return -1


func _unit_cell(unit: int) -> Vector2i:
	var cell: Array = state.units[unit].cell
	return Vector2i(cell[0], cell[1])


## Odd-R 格子的中心；奇數列往右半格。
func center(cell: Vector2i) -> Vector2:
	var x := sqrt(3.0) * (cell.x + 0.5 * (cell.y & 1) + 0.5)
	return ORIGIN + HEX_SIZE * Vector2(x, 1.5 * cell.y + 0.5)


## 離滑鼠最近的格子中心就是所在的六邊形；棋盤外回傳 (-1, -1)（邊緣外幾個像素仍算邊緣格）。
func cell_at(point: Vector2) -> Vector2i:
	var best := Vector2i(-1, -1)
	var best_distance := HEX_SIZE
	for y in int(state.map.height):
		for x in int(state.map.width):
			var distance := point.distance_to(center(Vector2i(x, y)))
			if distance < best_distance:
				best = Vector2i(x, y)
				best_distance = distance
	return best


func _hexagon(at: Vector2, size: float) -> PackedVector2Array:
	var points := PackedVector2Array()
	for i in 7:
		points.append(at + Vector2.from_angle(deg_to_rad(60.0 * i - 30.0)) * size)
	return points


func _text(at: Vector2, text: String, size: int, color: Color) -> void:
	var font := ThemeDB.fallback_font
	var width := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	draw_string(font, at - Vector2(width / 2, 0), text, HORIZONTAL_ALIGNMENT_LEFT, -1, size, color)


func _draw() -> void:
	if battle == null:
		_text(Vector2(960, 540), message, 32, Color.WHITE)
		return
	_draw_map()
	for i in state.units.size():
		_draw_unit(i)
	_draw_labels()
	_draw_panel()


func _draw_map() -> void:
	var width := int(state.map.width)
	for i in state.map.terrain.size():
		var cell := Vector2i(i % width, i / width)
		var at := center(cell)
		draw_colored_polygon(_hexagon(at, HEX_SIZE), TERRAIN[state.map.terrain[i]][1])
		if reach.has(cell):
			draw_colored_polygon(_hexagon(at, HEX_SIZE - 3), Color(1, 0.95, 0.35, 0.55))
			_text(at + Vector2(0, 6), str(reach[cell]), 18, Color.BLACK)
		draw_polyline(_hexagon(at, HEX_SIZE), Color(0, 0, 0, 0.35), 1.5, true)
	for s in state.map.structures:
		var at := center(Vector2i(s.x, s.y))
		draw_polyline(_hexagon(at, HEX_SIZE - 3), Color("5b2c83"), 3.0, true)


## 建築名稱最後畫並加白邊，才不會被部隊與鄰格蓋住。
func _draw_labels() -> void:
	var font := ThemeDB.fallback_font
	for s in state.map.structures:
		var width := font.get_string_size(s.label_zh, HORIZONTAL_ALIGNMENT_LEFT, -1, 15).x
		var at := center(Vector2i(s.x, s.y)) + Vector2(-width / 2, HEX_SIZE - 2)
		draw_string_outline(font, at, s.label_zh, HORIZONTAL_ALIGNMENT_LEFT, -1, 15, 5, Color.WHITE)
		draw_string(font, at, s.label_zh, HORIZONTAL_ALIGNMENT_LEFT, -1, 15, Color("3d1b5b"))


func _draw_unit(i: int) -> void:
	var unit: Dictionary = state.units[i]
	var at := center(_unit_cell(i))
	var color: Color = SIDE[unit.side][1]
	var tip := Vector2.from_angle(deg_to_rad(FACING[unit.facing]))
	draw_colored_polygon(
		PackedVector2Array([at + tip * 38, at + tip.rotated(0.6) * 26, at + tip.rotated(-0.6) * 26]),
		color,
	)
	draw_circle(at, 26, color.darkened(0.45) if unit.moved else color)
	if unit.is_commander:
		draw_arc(at, 28, 0, TAU, 32, Color.GOLD, 4, true)
	if i == selected:
		draw_polyline(_hexagon(at, HEX_SIZE - 2), Color.WHITE, 5, true)
	_text(at + Vector2(0, 0), unit.name_zh, 16, Color.WHITE)
	_text(at + Vector2(0, 17), unit.formation_zh, 13, Color.WHITE)


func _draw_panel() -> void:
	var lines := [state.map.name_zh, "", message, ""]
	if selected >= 0:
		var u: Dictionary = state.units[selected]
		lines += [
			"%s　%s%s" % [u.name_zh, SIDE[u.side][0], "總大將" if u.is_commander else ""],
			"%s　%s陣" % [CLASS_ZH[u.unit_class], u.formation_zh],
			"兵力 %d　士氣 %d" % [u.troops, u.morale],
			"機動力 %d%s" % [u.mobility, "（已移動）" if u.moved else ""],
			"",
		]
	lines += ["左鍵：選取、移動", "右鍵：取消選取", "R：重新開始", "", "金圈：總大將", "尖角：朝向", "格內數字：移動點數"]
	var font := ThemeDB.fallback_font
	var at := Vector2(PANEL_X, 90)
	for line: String in lines:
		draw_string(font, at, line, HORIZONTAL_ALIGNMENT_LEFT, -1, 22, Color.WHITE)
		at.y += 32
	at.y += 10
	for t in TERRAIN.values():
		draw_rect(Rect2(at - Vector2(0, 18), Vector2(24, 24)), t[1])
		draw_string(font, at + Vector2(36, 2), t[0], HORIZONTAL_ALIGNMENT_LEFT, -1, 20, Color.WHITE)
		at.y += 32
