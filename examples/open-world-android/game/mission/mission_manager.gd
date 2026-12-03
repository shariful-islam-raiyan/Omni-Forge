extends Node
## One original mission: "Package Run" -- pick up a package at a
## marked location, then deliver it to a drop-off point before a time
## limit expires. Deliberately simple (one objective, two checkpoints,
## a timer) -- a vertical slice needs one real mission with objective
## tracking, checkpoints, and completion/failure state, not a mission
## scripting system.

signal objective_updated(text: String)
signal mission_completed
signal mission_failed(reason: String)

enum State { NOT_STARTED, PICKED_UP, COMPLETE, FAILED }

const TIME_LIMIT_SEC := 180.0

var state: int = State.NOT_STARTED
var _elapsed: float = 0.0
var _active: bool = false

func start_mission() -> void:
	state = State.NOT_STARTED
	_elapsed = 0.0
	_active = true
	objective_updated.emit("Pick up the package (yellow marker).")

func _process(delta: float) -> void:
	if not _active:
		return
	_elapsed += delta
	if _elapsed > TIME_LIMIT_SEC:
		_fail("Ran out of time.")

func on_pickup_entered() -> void:
	if state != State.NOT_STARTED:
		return
	state = State.PICKED_UP
	objective_updated.emit("Deliver the package (green marker).")

func on_dropoff_entered() -> void:
	if state != State.PICKED_UP:
		return
	state = State.COMPLETE
	_active = false
	objective_updated.emit("Delivery complete!")
	mission_completed.emit()

func _fail(reason: String) -> void:
	state = State.FAILED
	_active = false
	objective_updated.emit("Mission failed: %s" % reason)
	mission_failed.emit(reason)

func time_remaining() -> float:
	return max(0.0, TIME_LIMIT_SEC - _elapsed)
