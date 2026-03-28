use bevy_ecs::prelude::*;
use bytes::Bytes;

#[derive(Event, Debug)]
pub struct DamageEvent {
    pub target: Entity,
    pub source: Entity,
    pub amount: f32,
}

#[derive(Event, Debug)]
pub struct DeathEvent {
    pub entity:    Entity,
    pub killed_by: Entity,
    pub xp_reward: u32,
}

#[derive(Event, Debug)]
pub struct BulletHitEvent {
    pub bullet: Entity,
    pub target: Entity,
}

#[derive(Event, Debug)]
pub struct PlayerInputEvent {
    pub entity: Entity,
    pub dx:     f32,
    pub dy:     f32,
    pub firing: bool,
    pub angle:  f32,
}

// ------------ Calculation -> Update. ------------

#[derive(Debug, Event)]
pub struct DamageEvent {
    pub target: Entity,
    pub source: Entity,
    pub amount: f32,
}
