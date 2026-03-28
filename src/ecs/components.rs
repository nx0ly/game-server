use bevy_ecs::{bundle::Bundle, component::Component};

const DEG: f32 = std::f32::consts::PI / 180.;

#[derive(Debug, Component)]
enum EntityType {
    Player,
    Ai,
    Shape,
}

#[derive(Debug, Component)]
pub struct Uuid(pub u32);

#[derive(Debug, Component)]
pub struct PlayerName<'a>(pub &'a str);

#[derive(Debug, Component)]
pub struct Position(pub f32, pub f32);

#[derive(Debug, Component)]
pub struct Velocity(pub f32, pub f32);

#[derive(Debug, Component)]
pub struct Health(pub f32, pub f32);

#[derive(Debug, Component)]
pub struct Level(pub u8);

#[derive(Debug, Component)]
pub struct Experience(pub u32);

#[derive(Debug, Component)]
pub struct WebSocketConnection {
    pub sender:   tokio::sync::mpsc::Sender<bytes::Bytes>,
    pub receiver: tokio::sync::mpsc::Receiver<bytes::Bytes>,
}

#[derive(Bundle, Debug)]
pub struct PlayerBundle {
    pub id:         Uuid,
    pub pos:        Position,
    pub vel:        Velocity,
    pub health:     Health,
    pub tank_class: TankClass,
    pub ws_conn:    WebSocketConnection,
}

#[derive(Debug, Component)]
pub struct UpgradeStats {
    pub health_regen:  u8,
    pub max_health:    u8,
    pub body_damage:   u8,
    pub bullet_speed:  u8,
    pub bullet_pen:    u8,
    pub bullet_damage: u8,
    pub reload:        u8,
    pub move_speed:    u8,
}

impl Default for UpgradeStats {
    fn default() -> Self {
        Self {
            health_regen:  0,
            max_health:    0,
            body_damage:   0,
            bullet_speed:  0,
            bullet_pen:    0,
            bullet_damage: 0,
            reload:        0,
            move_speed:    0,
        }
    }
}

// ------------ Tank Related Stuff ------------

#[derive(Debug, Clone, PartialEq, Component)]
pub enum TankClass {
    // T1
    Basic,
    // T2
    Twin,
    Sniper,
    MachineGun,
    FlankGuard,
    // T3
    TripleShot,
    QuadTank,
    Hunter,
    Assassin,
    Destroyer,
    Gunner,
    TwinFlank,
    TriAngle,
    // T4
    OctoTank,
    PentaShot,
    TripleTwin,
    Predator,
    Ranger,
    Stalker,
    Streamliner,
    Annihilator,
    Sprayer,
    Fighter,
    Booster,
}

impl TankClass {
    pub fn upgrades_from(&self) -> Option<TankClass> {
        match self
        {
            TankClass::Twin | TankClass::Sniper | TankClass::MachineGun | TankClass::FlankGuard =>
            {
                Some(TankClass::Basic)
            }

            TankClass::TripleShot | TankClass::QuadTank => Some(TankClass::Twin),
            TankClass::Hunter | TankClass::Assassin => Some(TankClass::Sniper),
            TankClass::Destroyer | TankClass::Gunner => Some(TankClass::MachineGun),
            TankClass::TwinFlank | TankClass::TriAngle => Some(TankClass::FlankGuard),

            TankClass::OctoTank => Some(TankClass::QuadTank),
            TankClass::PentaShot | TankClass::TripleTwin => Some(TankClass::TripleShot),
            TankClass::Predator | TankClass::Streamliner => Some(TankClass::Hunter),
            TankClass::Ranger | TankClass::Stalker => Some(TankClass::Assassin),
            TankClass::Annihilator | TankClass::Sprayer => Some(TankClass::Destroyer),
            TankClass::Fighter | TankClass::Booster => Some(TankClass::TriAngle),
            TankClass::Basic => None,
        }
    }
}

// ------------ Bullet Related Stuff ------------

#[derive(Debug, Clone, Component)]
pub struct BulletStats {
    pub damage:      f32,
    pub speed:       f32,
    pub penetration: f32,
    pub size:        f32,
    pub lifetime:    f32,
}

#[derive(Debug, Clone, Component)]
pub struct Barrel {
    pub angle:    f32,
    pub y_offset: f32,
    pub length:   f32,
    pub width:    f32,
    pub reload:   f32,
    pub bullet:   BulletStats,
}

#[derive(Debug, Clone, Component)]
pub struct Barrels(pub Vec<Barrel>);

// ------------ Tank Stats ------------

#[derive(Debug, Clone, Component)]
pub struct TankStats {
    pub max_health:   f32,
    pub move_speed:   f32,
    pub body_damage:  f32,
    pub health_regen: f32,
    pub fov:          f32,
}

// ------------ Presets ------------

fn stats(max_health: f32, move_speed: f32, fov: f32) -> TankStats {
    TankStats {
        max_health,
        move_speed,
        body_damage: 20.0,
        health_regen: 0.5,
        fov,
    }
}

fn b(
    angle_deg: f32,
    y_offset: f32,
    length: f32,
    width: f32,
    reload: f32,
    bullet: BulletStats,
) -> Barrel {
    Barrel {
        angle: angle_deg * DEG,
        y_offset,
        length,
        width,
        reload,
        bullet,
    }
}

fn std_bullet() -> BulletStats {
    BulletStats {
        damage:      8.0,
        speed:       20.0,
        penetration: 1.0,
        size:        1.00,
        lifetime:    2.0,
    }
}
fn sniper_bullet() -> BulletStats {
    BulletStats {
        damage:      14.0,
        speed:       40.0,
        penetration: 1.0,
        size:        0.90,
        lifetime:    4.0,
    }
}
fn assassin_bullet() -> BulletStats {
    BulletStats {
        damage:      16.0,
        speed:       50.0,
        penetration: 1.0,
        size:        0.85,
        lifetime:    5.0,
    }
}
fn ranger_bullet() -> BulletStats {
    BulletStats {
        damage:      16.0,
        speed:       55.0,
        penetration: 1.0,
        size:        0.85,
        lifetime:    7.0,
    }
}
fn mg_bullet() -> BulletStats {
    BulletStats {
        damage:      6.0,
        speed:       18.0,
        penetration: 0.8,
        size:        0.90,
        lifetime:    1.8,
    }
}
fn destroyer_bullet() -> BulletStats {
    BulletStats {
        damage:      35.0,
        speed:       16.0,
        penetration: 3.0,
        size:        2.00,
        lifetime:    2.5,
    }
}
fn annihil_bullet() -> BulletStats {
    BulletStats {
        damage:      50.0,
        speed:       14.0,
        penetration: 4.0,
        size:        2.80,
        lifetime:    2.5,
    }
}
fn gunner_bullet() -> BulletStats {
    BulletStats {
        damage:      5.0,
        speed:       24.0,
        penetration: 0.7,
        size:        0.65,
        lifetime:    1.8,
    }
}

fn std_b(angle_deg: f32, y: f32) -> Barrel {
    b(angle_deg, y, 1.8, 0.50, 0.50, std_bullet())
}

// ------------ Tank Defs ------------

pub struct TankDef {
    pub class:   TankClass,
    pub stats:   TankStats,
    pub barrels: Vec<Barrel>,
}

pub fn get_tank_def(class: TankClass) -> TankDef {
    let def = |c, s, barrels| TankDef {
        class: c,
        stats: s,
        barrels,
    };

    match class
    {
        // ------------ Tier 1 ------------
        TankClass::Basic => def(
            TankClass::Basic,
            stats(50.0, 5.0, 1.0),
            vec![std_b(0.0, 0.0)],
        ),

        // ------------ Tier 2 ------------
        TankClass::Twin => def(
            TankClass::Twin,
            stats(50.0, 5.0, 1.0),
            vec![std_b(0.0, -0.25), std_b(0.0, 0.25)],
        ),

        TankClass::Sniper => def(
            TankClass::Sniper,
            stats(50.0, 5.0, 1.5),
            vec![b(0.0, 0.0, 2.5, 0.45, 1.0, sniper_bullet())],
        ),

        TankClass::MachineGun => def(
            TankClass::MachineGun,
            stats(50.0, 5.0, 1.0),
            vec![b(0.0, 0.0, 1.8, 0.80, 0.1, mg_bullet())],
        ),

        TankClass::FlankGuard => def(
            TankClass::FlankGuard,
            stats(50.0, 5.0, 1.0),
            vec![std_b(0.0, 0.0), std_b(180.0, 0.0)],
        ),

        // ------------ Tier 3 ------------
        TankClass::TripleShot => def(
            TankClass::TripleShot,
            stats(50.0, 4.5, 1.0),
            vec![std_b(0.0, 0.0), std_b(25.0, 0.0), std_b(-25.0, 0.0)],
        ),

        TankClass::QuadTank => def(
            TankClass::QuadTank,
            stats(50.0, 5.0, 1.0),
            vec![std_b(0.0, 0.0), std_b(90.0, 0.0), std_b(180.0, 0.0), std_b(270.0, 0.0)],
        ),

        // Two stacked barrels — fire alternating large→small
        TankClass::Hunter => def(
            TankClass::Hunter,
            stats(50.0, 5.0, 1.5),
            vec![
                b(
                    0.0,
                    0.0,
                    2.3,
                    0.55,
                    0.8,
                    BulletStats {
                        damage:      12.0,
                        speed:       35.0,
                        penetration: 1.2,
                        size:        1.10,
                        lifetime:    3.5,
                    },
                ),
                b(
                    0.0,
                    0.0,
                    1.8,
                    0.40,
                    0.8,
                    BulletStats {
                        damage:      8.0,
                        speed:       40.0,
                        penetration: 0.9,
                        size:        0.80,
                        lifetime:    3.5,
                    },
                ),
            ],
        ),

        TankClass::Assassin => def(
            TankClass::Assassin,
            stats(50.0, 5.0, 2.0),
            vec![b(0.0, 0.0, 3.0, 0.45, 1.2, assassin_bullet())],
        ),

        TankClass::Destroyer => def(
            TankClass::Destroyer,
            stats(50.0, 4.0, 1.0),
            vec![b(0.0, 0.0, 2.0, 1.00, 2.5, destroyer_bullet())],
        ),

        // 4 small rapid-fire barrels in two rows
        TankClass::Gunner => def(
            TankClass::Gunner,
            stats(50.0, 5.0, 1.0),
            vec![
                b(0.0, -0.45, 1.8, 0.35, 0.2, gunner_bullet()),
                b(0.0, 0.45, 1.8, 0.35, 0.2, gunner_bullet()),
                b(0.0, -0.20, 2.0, 0.35, 0.2, gunner_bullet()),
                b(0.0, 0.20, 2.0, 0.35, 0.2, gunner_bullet()),
            ],
        ),

        TankClass::TwinFlank => def(
            TankClass::TwinFlank,
            stats(50.0, 5.0, 1.0),
            vec![std_b(0.0, -0.25), std_b(0.0, 0.25), std_b(180.0, -0.25), std_b(180.0, 0.25)],
        ),

        // Thruster tank — fast, shoots back for propulsion
        TankClass::TriAngle => def(
            TankClass::TriAngle,
            stats(50.0, 6.5, 1.0),
            vec![std_b(0.0, 0.0), std_b(150.0, -0.2), std_b(210.0, 0.2)],
        ),

        // ── Tier 4 ──────────────────────────────────────────────────────────
        TankClass::OctoTank => def(
            TankClass::OctoTank,
            stats(50.0, 5.0, 1.0),
            (0..8).map(|i| std_b(i as f32 * 45.0, 0.0)).collect(),
        ),

        TankClass::PentaShot => def(
            TankClass::PentaShot,
            stats(50.0, 4.5, 1.0),
            vec![
                std_b(0.0, 0.0),
                std_b(22.0, 0.0),
                std_b(-22.0, 0.0),
                std_b(44.0, 0.0),
                std_b(-44.0, 0.0),
            ],
        ),

        TankClass::TripleTwin => def(
            TankClass::TripleTwin,
            stats(50.0, 5.0, 1.0),
            vec![
                std_b(0.0, -0.25),
                std_b(0.0, 0.25),
                std_b(120.0, -0.25),
                std_b(120.0, 0.25),
                std_b(240.0, -0.25),
                std_b(240.0, 0.25),
            ],
        ),

        // Three stacked barrels fire in sequence — longest first
        TankClass::Predator => def(
            TankClass::Predator,
            stats(50.0, 5.0, 2.5),
            vec![
                b(
                    0.0,
                    0.0,
                    2.8,
                    0.60,
                    1.0,
                    BulletStats {
                        damage:      15.0,
                        speed:       42.0,
                        penetration: 1.5,
                        size:        1.2,
                        lifetime:    5.0,
                    },
                ),
                b(
                    0.0,
                    0.0,
                    2.3,
                    0.50,
                    1.0,
                    BulletStats {
                        damage:      12.0,
                        speed:       38.0,
                        penetration: 1.2,
                        size:        1.0,
                        lifetime:    5.0,
                    },
                ),
                b(
                    0.0,
                    0.0,
                    1.8,
                    0.42,
                    1.0,
                    BulletStats {
                        damage:      8.0,
                        speed:       35.0,
                        penetration: 0.9,
                        size:        0.8,
                        lifetime:    5.0,
                    },
                ),
            ],
        ),

        TankClass::Ranger => def(
            TankClass::Ranger,
            stats(50.0, 5.0, 3.0),
            vec![b(0.0, 0.0, 3.5, 0.42, 1.5, ranger_bullet())],
        ),

        // Identical barrels to Assassin — stealth is a separate Stealth component
        TankClass::Stalker => def(
            TankClass::Stalker,
            stats(50.0, 5.5, 2.0),
            vec![b(0.0, 0.0, 3.0, 0.45, 1.2, assassin_bullet())],
        ),

        // 5 rapid-fire stacked barrels, each slightly longer
        TankClass::Streamliner => def(
            TankClass::Streamliner,
            stats(50.0, 5.0, 1.5),
            (0..5)
                .map(|i| {
                    b(
                        0.0,
                        0.0,
                        1.6 + i as f32 * 0.25,
                        0.40 - i as f32 * 0.02,
                        0.15,
                        BulletStats {
                            damage:      5.0,
                            speed:       28.0,
                            penetration: 0.8,
                            size:        0.75,
                            lifetime:    2.5,
                        },
                    )
                })
                .collect(),
        ),

        TankClass::Annihilator => def(
            TankClass::Annihilator,
            stats(50.0, 3.5, 1.0),
            vec![b(0.0, 0.0, 2.0, 1.40, 3.5, annihil_bullet())],
        ),

        // MG barrel + small inaccurate barrel for spray effect
        TankClass::Sprayer => def(
            TankClass::Sprayer,
            stats(50.0, 5.0, 1.0),
            vec![
                b(0.0, 0.0, 1.8, 0.80, 0.10, mg_bullet()),
                b(
                    0.0,
                    0.0,
                    2.0,
                    0.35,
                    0.10,
                    BulletStats {
                        damage:      5.0,
                        speed:       16.0,
                        penetration: 0.7,
                        size:        0.70,
                        lifetime:    1.5,
                    },
                ),
            ],
        ),

        // Front + 2 sides + 2 diagonal rear
        TankClass::Fighter => def(
            TankClass::Fighter,
            stats(50.0, 6.5, 1.0),
            vec![
                std_b(0.0, 0.0),
                std_b(90.0, 0.0),
                std_b(270.0, 0.0),
                std_b(135.0, 0.0),
                std_b(225.0, 0.0),
            ],
        ),

        // Front + 4 rear thrusters
        TankClass::Booster => def(
            TankClass::Booster,
            stats(50.0, 7.5, 1.0),
            vec![
                std_b(0.0, 0.0),
                std_b(180.0, -0.25),
                std_b(180.0, 0.25),
                std_b(150.0, 0.0),
                std_b(210.0, 0.0),
            ],
        ),
    }
}
