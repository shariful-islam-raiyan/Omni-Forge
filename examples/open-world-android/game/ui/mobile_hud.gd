extends CanvasLayer
## The mobile touch interface: a virtual movement joystick, a drag-to-
## look region, interact/jump buttons, vehicle throttle/brake buttons
## (shown only while driving), and an objective/HUD readout. Built
## procedurally with anchor presets (not a hand-authored .tscn) so it
## scales across the common landscape aspect ratios a phone/emulator
## would actually use -- see this example's README for why this
## wasn't run-verified in a real editor on this machine.

const JOYSTICK_RADIUS := 70.0

var objective_label: Label
var _joystick_base: Control
var _joystick_knob: Control
var _vehicle_controls: Control
var _joystick_touch_index: int = -1
var _joystick_origin: Vector2 = Vector2.ZERO
var _look_touch_index: int = -1

func _ready() -> void:
	layer = 10
	_build_hud()

func _build_hud() -> void:
	var root := Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(root)

	objective_label = Label.new()
	objective_label.set_anchors_preset(Control.PRESET_TOP_LEFT)
	objective_label.position = Vector2(24, 24)
	objective_label.text = "Starting mission..."
	root.add_child(objective_label)

	_joystick_base = Control.new()
	_joystick_base.set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	_joystick_base.position = Vector2(40, -200)
	_joystick_base.size = Vector2(JOYSTICK_RADIUS * 2, JOYSTICK_RADIUS * 2)
	root.add_child(_joystick_base)

	_joystick_knob = Control.new()
	_joystick_knob.set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	_joystick_knob.position = Vector2(40 + JOYSTICK_RADIUS * 0.5, -200 + JOYSTICK_RADIUS * 0.5)
	_joystick_knob.size = Vector2(JOYSTICK_RADIUS, JOYSTICK_RADIUS)
	root.add_child(_joystick_knob)

	var interact_btn := Button.new()
	interact_btn.text = "Interact"
	interact_btn.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
	interact_btn.position = Vector2(-220, -160)
	interact_btn.pressed.connect(func() -> void: TouchInput.emit_interact())
	root.add_child(interact_btn)

	var jump_btn := Button.new()
	jump_btn.text = "Jump"
	jump_btn.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
	jump_btn.position = Vector2(-220, -100)
	jump_btn.pressed.connect(func() -> void: TouchInput.emit_jump())
	root.add_child(jump_btn)

	_vehicle_controls = Control.new()
	_vehicle_controls.set_anchors_preset(Control.PRESET_BOTTOM_RIGHT)
	_vehicle_controls.position = Vector2(-220, -240)
	_vehicle_controls.size = Vector2(200, 80)
	_vehicle_controls.visible = false
	root.add_child(_vehicle_controls)

	var throttle_btn := Button.new()
	throttle_btn.text = "Gas"
	throttle_btn.position = Vector2(0, 0)
	throttle_btn.button_down.connect(func() -> void: TouchInput.set_vehicle_input(1.0, 0.0, TouchInput.steer))
	throttle_btn.button_up.connect(func() -> void: TouchInput.set_vehicle_input(0.0, TouchInput.brake, TouchInput.steer))
	_vehicle_controls.add_child(throttle_btn)

	var brake_btn := Button.new()
	brake_btn.text = "Brake"
	brake_btn.position = Vector2(100, 0)
	brake_btn.button_down.connect(func() -> void: TouchInput.set_vehicle_input(TouchInput.throttle, 1.0, TouchInput.steer))
	brake_btn.button_up.connect(func() -> void: TouchInput.set_vehicle_input(TouchInput.throttle, 0.0, TouchInput.steer))
	_vehicle_controls.add_child(brake_btn)

func set_objective_text(text: String) -> void:
	objective_label.text = text

func set_driving(is_driving: bool) -> void:
	_vehicle_controls.visible = is_driving
	_joystick_base.visible = not is_driving
	_joystick_knob.visible = not is_driving

func _input(event: InputEvent) -> void:
	if event is InputEventScreenTouch:
		_handle_touch(event)
	elif event is InputEventScreenDrag:
		_handle_drag(event)

func _handle_touch(event: InputEventScreenTouch) -> void:
	var in_joystick := _joystick_base.get_global_rect().has_point(event.position)
	if event.pressed:
		if in_joystick and _joystick_touch_index == -1:
			_joystick_touch_index = event.index
			_joystick_origin = event.position
		elif not in_joystick and _look_touch_index == -1:
			_look_touch_index = event.index
	else:
		if event.index == _joystick_touch_index:
			_joystick_touch_index = -1
			TouchInput.set_movement(Vector2.ZERO)
			_joystick_knob.position = _joystick_base.position + Vector2(JOYSTICK_RADIUS * 0.5, JOYSTICK_RADIUS * 0.5)
			TouchInput.set_vehicle_input(0.0, TouchInput.brake, 0.0)
		elif event.index == _look_touch_index:
			_look_touch_index = -1

func _handle_drag(event: InputEventScreenDrag) -> void:
	if event.index == _joystick_touch_index:
		var delta := (event.position - _joystick_origin).limit_length(JOYSTICK_RADIUS)
		_joystick_knob.position = _joystick_base.position + Vector2(JOYSTICK_RADIUS * 0.5, JOYSTICK_RADIUS * 0.5) + delta
		var normalized := delta / JOYSTICK_RADIUS
		TouchInput.set_movement(normalized)
		if _vehicle_controls.visible:
			TouchInput.set_vehicle_input(TouchInput.throttle, TouchInput.brake, -normalized.x)
	elif event.index == _look_touch_index:
		TouchInput.set_look_delta(event.relative * 0.01)
