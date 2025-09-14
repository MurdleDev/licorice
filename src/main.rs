use std::time::Instant;
use clap::{Parser};
use env_logger::{self, Env};
use crate::network::server::{do_shutdown, Server};
use log;

mod network;
mod cfg;

#[derive(Parser, Debug)]
#[command(about, long_about = None)]
struct CliArgs {
    #[arg(short, long)]
    config: String,
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8
}

#[tokio::main]
async fn main() {
    // parse cli args
    let args = CliArgs::parse();

    // setup logger
    let log_level = if args.verbose > 0 { "debug" } else { "info" };
    env_logger::Builder::from_env(Env::default().default_filter_or(log_level)).init();

    // we record the time that the server takes to create
    let time = Instant::now();
    log::info!("Starting licorice server...");

    // load config
    log::info!("Loading config...");
    match cfg::load(&args.config) {
        Ok(_) => log::info!("Config loaded successfully"),
        Err(e) => {
            log::error!("Failed to load config: {}", e);
            return;
        }
    }

    // setup termination handler
    ctrlc::set_handler(move || {
        do_shutdown();
    })
    .expect("Error setting termination handler");

    // create the server
    let mut server = Server::new().await;
    log::info!("Server started on port 25565, took {}ms", time.elapsed().as_millis());
    server.init().await;
}