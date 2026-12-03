extends Node
## Autoload singleton (registered in project.godot as "TouchInput").
##
## A single real place the mobile HUD (ui/mobile_hud.gd) writes touch
## input into, and the player/vehicle scripts read it from -- so the
## gameplay scripts don't need to know anything about Control nodes or
## touch events directly. Also usable from a desktop editor session
## since player.gd/vehicle.gd fall back to built-in keyboard actions
## when this stays at its zero default.

signal interact_pressed
signal jump_pressed

var movement: Vector2 = Vector2.ZERO
var look_delta: Vector2 = Vector2.ZERO
var throttle: float = 0.0
var brake: float = 0.0
var steer: float = 0.0

func set_movement(v: Vector2) -> void:
	movement = v

func set_look_delta(delta: Vector2) -> void:
	look_delta += delta

## Reads and clears the accumulated look delta -- a camera consumer
## calls this once per frame so drag input doesn't keep accumulating
## between reads.
func consume_look_delta() -> Vector2:
	var d := look_delta
	look_delta = Vector2.ZERO
	return d

func set_vehicle_input(new_throttle: float, new_brake: float, new_steer: float) -> void:
	throttle = new_throttle
	brake = new_brake
	steer = new_steer

func emit_interact() -> void:
	interact_pressed.emit()

func emit_jump() -> void:
	jump_pressed.emit()
