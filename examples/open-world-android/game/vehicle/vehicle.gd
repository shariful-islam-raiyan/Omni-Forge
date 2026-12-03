extends VehicleBody3D
## A single drivable vehicle: steering, acceleration/braking via Godot's
## real `VehicleBody3D`/`VehicleWheel3D` physics nodes, plus enter/exit
## so the player can drive it. Built procedurally in `_ready()` -- see
## this example's README.

const MAX_ENGINE_FORCE := 120.0
const MAX_BRAKE_FORCE := 4.0
const MAX_STEER_RADIANS := 0.6

var _driver: Node3D = null
var _camera: Camera3D
var _exit_marker: Node3D

func _ready() -> void:
	add_to_group("vehicle")
	_build_body()
	_build_wheels()
	_build_camera()
	_exit_marker = Node3D.new()
	_exit_marker.position = Vector3(2.2, 0.0, 0.0)
	add_child(_exit_marker)

func _build_body() -> void:
	var collision := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(1.8, 1.0, 4.0)
	collision.shape = box
	collision.position = Vector3(0, 0.6, 0)
	add_child(collision)

	var mesh := MeshInstance3D.new()
	var box_mesh := BoxMesh.new()
	box_mesh.size = Vector3(1.8, 1.0, 4.0)
	mesh.mesh = box_mesh
	mesh.position = Vector3(0, 0.6, 0)
	var mat := StandardMaterial3D.new()
	mat.albedo_color = Color(0.2, 0.4, 0.8)
	mesh.material_override = mat
	add_child(mesh)

func _build_wheels() -> void:
	var positions := {
		"wheel_fl": Vector3(-0.9, 0.2, 1.4),
		"wheel_fr": Vector3(0.9, 0.2, 1.4),
		"wheel_rl": Vector3(-0.9, 0.2, -1.4),
		"wheel_rr": Vector3(0.9, 0.2, -1.4),
	}
	for wheel_name in positions.keys():
		var wheel := VehicleWheel3D.new()
		wheel.name = wheel_name
		wheel.position = positions[wheel_name]
		wheel.use_as_steering = wheel_name.ends_with("fl") or wheel_name.ends_with("fr")
		wheel.use_as_traction = true
		wheel.wheel_radius = 0.35
		wheel.wheel_rest_length = 0.15
		add_child(wheel)

		var wheel_mesh := MeshInstance3D.new()
		var cyl := CylinderMesh.new()
		cyl.top_radius = 0.35
		cyl.bottom_radius = 0.35
		cyl.height = 0.3
		wheel_mesh.mesh = cyl
		wheel_mesh.rotation_degrees.z = 90.0
		var mat := StandardMaterial3D.new()
		mat.albedo_color = Color(0.05, 0.05, 0.05)
		wheel_mesh.material_override = mat
		wheel.add_child(wheel_mesh)

func _build_camera() -> void:
	var spring_arm := SpringArm3D.new()
	spring_arm.position = Vector3(0, 1.4, 0)
	spring_arm.rotation_degrees.x = -12.0
	spring_arm.spring_length = 7.0
	add_child(spring_arm)
	_camera = Camera3D.new()
	_camera.current = false
	spring_arm.add_child(_camera)

func enter(driver: Node3D) -> void:
	_driver = driver
	_camera.current = true

func exit() -> void:
	_driver = null
	_camera.current = false
	engine_force = 0.0
	brake = MAX_BRAKE_FORCE

func is_driven() -> bool:
	return _driver != null

func get_exit_position() -> Vector3:
	return _exit_marker.global_position

func _physics_process(_delta: float) -> void:
	if _driver == null:
		return

	var throttle := TouchInput.throttle
	var brake_input := TouchInput.brake
	var steer_input := TouchInput.steer
	if throttle == 0.0 and brake_input == 0.0 and steer_input == 0.0:
		# Desktop/editor fallback.
		throttle = Input.get_axis("ui_down", "ui_up")
		steer_input = Input.get_axis("ui_right", "ui_left")

	engine_force = throttle * MAX_ENGINE_FORCE
	brake = MAX_BRAKE_FORCE if brake_input > 0.0 else 0.0
	steering = steer_input * MAX_STEER_RADIANS
