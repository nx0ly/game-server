// Purpose of having a dedicated update system it to optimize parallelism by the
// bevy ECS. Previous systems followed this sort of process:
//
// Movement (writes Position) -> Collision (reads Position, writes Health) ->
// ...
//
// Instead, using this system we can defer writes:
//
// Movement (reads Velocity) ─┐
// Collision (reads Position) ─┤ all run in parallel
// ChatEvent (reads input)   ─┘
//                             └──► Write phase (mutates Health, Position, etc.)
//                                  └──► Broadcast
//

use crate::ecs::{self, Position, Velocity};

/// Enum containing the update types.
/// These events will be handled at the end of each tick.
/// This prevents continous locking, which is slow.
enum UpdateTypes<'a> {
    CoordinateUpdates(bumpalo::collections::Vec<'a, UpdateCoordinateEntry>),
}

struct UpdateCoordinateEntry {
    pub id:  crate::ecs::components::Uuid,
    pub pos: Position,
    pub vel: Velocity,
}
