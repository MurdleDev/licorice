use std::sync::{atomic::AtomicBool};
use tokio::{net::TcpListener, sync::Notify};
use crate::network::NetworkClient;
use log;

pub static IS_RUNNING: AtomicBool = AtomicBool::new(true);
pub static SHUTDOWN_NOTIFY: Notify = Notify::const_new();

pub fn do_shutdown() {
    log::info!("Shutting down, goodbye!");
    IS_RUNNING.store(false, std::sync::atomic::Ordering::Relaxed);
    SHUTDOWN_NOTIFY.notify_waiters();
}

pub struct Server {
    pub listener: TcpListener,
    pub current_client_id: u64
}

impl Server {
    pub async fn new() -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:25565")
            .await
            .expect("Failed to start listener");

        Self {
            listener: listener,
            current_client_id: 1
        }
    }

    pub async fn init(&mut self) {
        while IS_RUNNING.load(std::sync::atomic::Ordering::Relaxed) {
            self.step().await;
        }
    }

    async fn step(&mut self) -> bool {
        tokio::select! {
            result = self.listener.accept() => {
                match result {
                    Ok((socket, addr)) => {
                        let client_id = self.current_client_id;
                        self.current_client_id += 1;
                        log::info!("Accepted client connection from {addr}; Client ID: {client_id}");

                        tokio::spawn(async move {
                            let mut network = NetworkClient::new(socket, client_id);
                            network.process_packets().await;
                            log::info!("Client {client_id} disconnected");
                        });
                    },
                    Err(e) => {
                        log::error!("Failed to accept client connection: {e}");
                    }
                }
            }
            () = SHUTDOWN_NOTIFY.notified() => {
                return false;
            }
        }
        return true;
    }
}