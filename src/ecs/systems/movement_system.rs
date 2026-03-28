/*
*
* Change Detection
Bevy ECS tracks all changes to Components and Resources.

Queries can filter for changed Components:

use bevy_ecs::prelude::*;

#[derive(Component)]
struct Position { x: f32, y: f32 }
#[derive(Component)]
struct Velocity { x: f32, y: f32 }

// Gets the Position component of all Entities whose Velocity has changed since the last run of the System
fn system_changed(query: Query<&Position, Changed<Velocity>>) {
    for position in &query {
    }
}

// Gets the Position component of all Entities that had a Velocity component added since the last run of the System
fn system_added(query: Query<&Position, Added<Velocity>>) {
    for position in &query {
    }
}
*/

/*
EXAMPLE
MAKE SURE TO CHANGE

// systems/calculation.rs

pub fn movement_system(
    mut query: Query<(&mut Position, &Velocity)>,
) {
    for (mut pos, vel) in query.iter_mut() {
        pos.0 += vel.0;
        pos.1 += vel.1;
    }
}

pub fn input_system(
    mut events:  EventReader<PlayerInputEvent>,
    mut query:   Query<(&mut Velocity, &TankStats)>,
) {
    for event in events.read() {
        if let Ok((mut vel, stats)) = query.get_mut(event.entity) {
            vel.0 = event.dx * stats.move_speed;
            vel.1 = event.dy * stats.move_speed;
        }
    }
}

pub fn collision_system(
    bullets:  Query<(Entity, &Position), With<BulletTag>>,
    targets:  Query<(Entity, &Position, &Health), Without<BulletTag>>,
    mut damage_events: EventWriter<DamageEvent>,
    mut hit_events:    EventWriter<BulletHitEvent>,
) {
    for (bullet_entity, bullet_pos) in bullets.iter() {
        for (target_entity, target_pos, _) in targets.iter() {
            if in_range(bullet_pos, target_pos, 1.0) {
                damage_events.send(DamageEvent {
                    target: target_entity,
                    source: bullet_entity,
                    amount: 10.0,
                });
                hit_events.send(BulletHitEvent {
                    bullet: bullet_entity,
                    target: target_entity,
                });
            }
        }
    }
}
*/

pub fn movement_system() {}
