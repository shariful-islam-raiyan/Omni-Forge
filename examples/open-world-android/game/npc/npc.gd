extends CharacterBody3D
## A simple pedestrian: walks a loop of waypoints, turning to face its
## direction of travel. Intentionally minimal (no avoidance, no
## animation state machine) -- a vertical slice needs "a few NPCs" and
## "basic pedestrian movement", not a full crowd-simulation system.

const WALK_SPEED := 2.0
const ARRIVE_RADIUS := 0.5
const ROTATION_SPEED := 6.0

var waypoints: Array[Vector3] = []
var _target_index: int = 0

var gravity: float = ProjectSettings.get_setting("physics/3d/default_gravity")

func _ready() -> void:
	_build_body()
	if waypoints.is_empty():
		# A small default loop around the spawn point so a stray NPC
		# with no waypoints assigned still does something real.
		var origin := position
		waypoints = [
			origin + Vector3(4, 0, 0),
			origin + Vector3(4, 0, 4),
			origin + Vector3(0, 0, 4),
			origin,
		]

func _build_body() -> void:
	var collision := CollisionShape3D.new()
	var capsule := CapsuleShape3D.new()
	capsule.radius = 0.35
	capsule.height = 1.7
	collision.shape = capsule
	collision.position = Vector3(0, 0.85, 0)
	add_child(collision)

	var mesh := MeshInstance3D.new()
	var capsule_mesh := CapsuleMesh.new()
	capsule_mesh.radius = 0.35
	capsule_mesh.height = 1.7
	mesh.mesh = capsule_mesh
	mesh.position = Vector3(0, 0.85, 0)
	var mat := StandardMaterial3D.new()
	mat.albedo_color = Color(0.5, 0.55, 0.65)
	mesh.material_override = mat
	add_child(mesh)

func _physics_process(delta: float) -> void:
	if waypoints.is_empty():
		return

	var target: Vector3 = waypoints[_target_index]
	var to_target := target - global_position
	to_target.y = 0.0

	if to_target.length() < ARRIVE_RADIUS:
		_target_index = (_target_index + 1) % waypoints.size()
	else:
		var dir := to_target.normalized()
		velocity.x = dir.x * WALK_SPEED
		velocity.z = dir.z * WALK_SPEED
		var target_yaw := atan2(dir.x, dir.z)
		rotation.y = lerp_angle(rotation.y, target_yaw, ROTATION_SPEED * delta)

	if not is_on_floor():
		velocity.y -= gravity * delta
	else:
		velocity.y = 0.0

	move_and_slide()
