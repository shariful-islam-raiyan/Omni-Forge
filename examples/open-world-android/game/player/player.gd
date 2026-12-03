extends CharacterBody3D
## Third-person player controller: walk/run, jump, third-person camera
## (SpringArm3D boom with touch-drag look), and interacting with/entering
## a nearby vehicle. Built procedurally in `_ready()` rather than hand-
## authored into player.tscn's resource tree -- see this example's
## README for why.

const WALK_SPEED := 4.0
const RUN_SPEED := 8.0
const JUMP_VELOCITY := 4.5
const ROTATION_SPEED := 10.0
const CAMERA_PITCH_MIN := -60.0
const CAMERA_PITCH_MAX := 20.0

signal driving_state_changed(is_driving: bool)

var gravity: float = ProjectSettings.get_setting("physics/3d/default_gravity")

var _mesh: MeshInstance3D
var _camera_pivot: Node3D
var _spring_arm: SpringArm3D
var _camera: Camera3D
var _interact_area: Area3D
var _current_vehicle: Node3D = null

func _ready() -> void:
	_build_body()
	_build_camera_rig()
	_build_interact_area()
	TouchInput.interact_pressed.connect(_on_interact_pressed)
	TouchInput.jump_pressed.connect(_on_jump_pressed)

func _build_body() -> void:
	var collision := CollisionShape3D.new()
	var capsule := CapsuleShape3D.new()
	capsule.radius = 0.4
	capsule.height = 1.8
	collision.shape = capsule
	collision.position = Vector3(0, 0.9, 0)
	add_child(collision)

	_mesh = MeshInstance3D.new()
	var capsule_mesh := CapsuleMesh.new()
	capsule_mesh.radius = 0.4
	capsule_mesh.height = 1.8
	_mesh.mesh = capsule_mesh
	_mesh.position = Vector3(0, 0.9, 0)
	var mat := StandardMaterial3D.new()
	mat.albedo_color = Color(0.85, 0.65, 0.2)
	_mesh.material_override = mat
	add_child(_mesh)

func _build_camera_rig() -> void:
	_camera_pivot = Node3D.new()
	_camera_pivot.position = Vector3(0, 1.4, 0)
	add_child(_camera_pivot)

	_spring_arm = SpringArm3D.new()
	_spring_arm.spring_length = 5.0
	_spring_arm.rotation_degrees.x = -10.0
	_camera_pivot.add_child(_spring_arm)

	_camera = Camera3D.new()
	_spring_arm.add_child(_camera)

func _build_interact_area() -> void:
	_interact_area = Area3D.new()
	var shape := CollisionShape3D.new()
	var sphere := SphereShape3D.new()
	sphere.radius = 2.5
	shape.shape = sphere
	_interact_area.add_child(shape)
	_interact_area.position = Vector3(0, 0.9, 0)
	add_child(_interact_area)

func _physics_process(delta: float) -> void:
	if _current_vehicle != null:
		# Driving: the vehicle owns physics; the player body stays put
		# and hidden (see enter_vehicle/exit_vehicle below).
		return

	_apply_look(delta)

	var move_input: Vector2 = TouchInput.movement
	if move_input == Vector2.ZERO:
		# Desktop/editor fallback via Godot's built-in UI actions.
		move_input = Input.get_vector("ui_left", "ui_right", "ui_up", "ui_down")

	var basis_forward := -global_transform.basis.z
	var basis_right := global_transform.basis.x
	var wish_dir := (basis_right * move_input.x + basis_forward * -move_input.y)
	wish_dir.y = 0.0
	wish_dir = wish_dir.normalized() if wish_dir.length() > 0.001 else Vector3.ZERO

	var speed := RUN_SPEED if move_input.length() > 0.8 else WALK_SPEED
	velocity.x = wish_dir.x * speed
	velocity.z = wish_dir.z * speed

	if wish_dir.length() > 0.01:
		var target_yaw := atan2(wish_dir.x, wish_dir.z)
		rotation.y = lerp_angle(rotation.y, target_yaw, ROTATION_SPEED * delta)

	if not is_on_floor():
		velocity.y -= gravity * delta
	elif Input.is_action_just_pressed("ui_accept") or _jump_requested():
		velocity.y = JUMP_VELOCITY

	move_and_slide()

var _jump_latch := false

func _jump_requested() -> bool:
	# TouchInput's jump signal sets a one-frame latch (see _ready below);
	# consumed here so a jump isn't triggered every physics frame.
	if _jump_latch:
		_jump_latch = false
		return true
	return false

func _on_jump_pressed() -> void:
	_jump_latch = true

func _apply_look(_delta: float) -> void:
	var look := TouchInput.consume_look_delta()
	if look == Vector2.ZERO:
		return
	rotation.y -= look.x
	_spring_arm.rotation_degrees.x = clampf(
		_spring_arm.rotation_degrees.x - look.y, CAMERA_PITCH_MIN, CAMERA_PITCH_MAX
	)

func _on_interact_pressed() -> void:
	if _current_vehicle != null:
		exit_vehicle()
		return
	for body in _interact_area.get_overlapping_bodies():
		if body.has_method("enter") and body.is_in_group("vehicle"):
			enter_vehicle(body)
			return

func enter_vehicle(vehicle: Node3D) -> void:
	_current_vehicle = vehicle
	visible = false
	set_collision_layer_value(1, false)
	vehicle.enter(self)
	driving_state_changed.emit(true)

func exit_vehicle() -> void:
	if _current_vehicle == null:
		return
	var exit_pos: Vector3 = _current_vehicle.get_exit_position()
	_current_vehicle.exit()
	_current_vehicle = null
	visible = true
	set_collision_layer_value(1, true)
	global_position = exit_pos
	driving_state_changed.emit(false)

func is_driving() -> bool:
	return _current_vehicle != null
