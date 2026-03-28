use bevy_ecs::{schedule::SystemSet, world::World as BevyWorld};

pub mod components;
pub mod events;
pub mod systems;

use bevy_ecs::prelude::*;
pub use components::*;

pub struct World {
    pub bevy_world: BevyWorld,
}

impl World {
    pub fn broacast_all(&mut self, data: bytes::Bytes) {
        self.bevy_world
            .query::<(&Uuid, &Position, &Velocity, &Health, &TankClass, &WebSocketConnection)>()
            .par_iter(&self.bevy_world)
            .for_each(|(uuid, pos, vel, hp, class, conn)| {
                let _ = conn.sender.try_send(data.clone());
            });
    }
}

#[derive(Debug, SystemSet, Clone, PartialEq, Eq, Hash)]
pub enum GamePhase {
    Input,
    Calculation,
    Apply,
    Broadcast,
}

pub struct GameLoop {
    pub world:    World,
    pub schedule: bevy_ecs::schedule::Schedule,
    pub tick:     u64,
    pub input_rx: mpsc::Receiver<PlayerInputEvent>,
}

impl GameLoop {
    pub fn new(input_rx: mpsc::Receiver<PlayerInputEvent>) -> Self {
        let mut world = World {
            bevy_world: BevyWorld::new(),
        };

        // ------------ Register Events. ------------
        world.bevy_world.init_resource::<Events<events::PlayerInputEvent>>();
        world.bevy_world.init_resource::<Events<events::BulletHitEvent>>();
        world.bevy_world.init_resource::<Events<events::DamageEvent>>();
        world.bevy_world.init_resource::<Events<events::DeathEvent>>();

        // Configure scheduler.
        let mut schedule = Schedule::default();
        schedule.set_executor_kind(ExecutorKind::MultiThreaded);

        // Chain phases.
        schedule.configure_sets(
            (
                GamePhase::Input,
                GamePhase::Calculation,
                GamePhase::Apply,
                GamePhase::Broadcast,
            )
                .chain(),
        );

        // ------------ Link systems with game phases. ------------
        schedule.add_systems((systems::handle_input_events).in_set(GamePhase::Input));

        schedule.add_systems((systems::movement_system, systems::collision_system).in_set(GamePhase::Calculation));

        schedule.add_systems((systems::damage_system, systems::xp_system).in_set(GamePhase::Apply));

        schedule.add_systems((systems::broadcast_system).in_set(GamePhase::Broadcast));

        Self {
            world,
            schedule,
            tick: 0,
            input_rx,
        }
    }

    pub fn tick(&mut self) {
        // drain events into the ecs.
        let mut events = self.world.resource_mut::<Events<PlayerInputEvent>>();
        while let Ok(event) = self.input_rx.try_recv()
        {
            events.send(event);
        }

        self.world.resource_mut::<Events<events::DamageEvent>>().update();
        self.world.resource_mut::<Events<events::DeathEvent>>().update();
        self.world.resource_mut::<Events<events::BulletHitEvent>>().update();

        self.schedule.run(&mut self.world.bevy_world);
        self.tick += 1;
    }
}
