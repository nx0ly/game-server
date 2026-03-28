use bevy_ecs::schedule::{IntoScheduleConfigs, ScheduleBuildPass, ScheduleLabel};
use mimalloc::MiMalloc;
use tracing::{Level, instrument::WithSubscriber};
use tracing_subscriber::FmtSubscriber;

use crate::{
    ecs::{GameLoop, GamePhase, events::PlayerInputEvent},
    errors::Errors,
};

// Reconfigure the global allocator to a more efficient alternative.
#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

// Inclue relevant stuff.
mod config;
mod ecs;
mod errors;
mod network;

#[tokio::main]
async fn main() -> Result<(), errors::Errors> {
    // Configure the 'tracing' system.
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .with_ansi(true)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed!");

    // ------------ Game. ------------

    // Input pipeline. Connections push here, and game loop drains each tick.
    let (input_tx, input_rx) = tokio::sync::mpsc::channel::<PlayerInputEvent>(1024);

    let game = GameLoop::new(input_rx);

    // ------------ Networking. ------------

    // Create the event loop and TCP listener we'll accept connections on.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;

    // todo: handle incoming connections here!
    tokio::spawn(async move {
        loop
        {
            if let Ok((stream, addr)) = listener.accept().await
            {
                tracing::info!("new connection from {addr}");
                let tx = input_tx.clone();
                tokio::spawn(async move {
                    network::handle_connection(stream, tx).await;
                });
            }
        }
    });

    // 'spawn_blocking' puts the tick loop on its own dedicated thread.
    let tick_handle = tokio::task::spawn_blocking(move || {
        let tick_rate = Duration::from_millis(67);
        loop
        {
            let start = std::time::Instant::now();
            game.tick();
            let elapsed = start.elapsed();

            if elapsed < tick_rate
            {
                std::thread::sleep(tick_rate - elapsed);
            }
        }
    });

    tokio::signal::ctrl_c().await?;
    tracing::info!("shutting down.");

    Ok(())
}
