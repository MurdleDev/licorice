use std::{io::{self, Error, ErrorKind}};
use tokio::{io::{BufReader, BufWriter}, net::{tcp::{OwnedReadHalf, OwnedWriteHalf}, TcpStream}};
use tokio_byteorder::AsyncReadBytesExt;
use crate::{network::{protocol::{ClientState, InLoginPacket, InPacket, OutLoginPacket, OutPacket}}};

pub mod protocol;
pub mod server;

pub struct NetworkPlayer {
    pub username: String
}

pub struct NetworkClient {
    id: u64,
    reader: BufReader<OwnedReadHalf>,
    writer: BufWriter<OwnedWriteHalf>,
    client_state: ClientState,
    is_connected: bool,
    player_data: Option<NetworkPlayer>
}

fn is_connection_closed(e: &std::io::Error) -> bool {
    use std::io::ErrorKind;
    matches!(e.kind(), ErrorKind::ConnectionReset | ErrorKind::BrokenPipe | ErrorKind::UnexpectedEof)
}

impl NetworkClient {
    pub fn new(socket: TcpStream, client_id: u64) -> Self {
        let (reader_half, writer_half) = socket.into_split();
        Self {
            id: client_id,
            reader: BufReader::new(reader_half),
            writer: BufWriter::new(writer_half),
            client_state: ClientState::Status,
            is_connected: true,
            player_data: None
        }
    }

    pub async fn read_packet(&mut self) -> io::Result<InPacket> {
        let packet_id = self.reader.read_u8().await?;
        let packet = InPacket::read(packet_id, &mut self.reader).await;

        match packet {
            InPacket::Handshake => {
                self.client_state = ClientState::Handshaking;
                return Ok(packet);
            },
            InPacket::Unknown(id) => Err(Error::new(
                ErrorKind::InvalidData,
                format!("Unknown packet ID: {:#04x}", id),
            )),
            _ => Ok(packet),
        }
    }

    pub async fn process_packets(&mut self) {
        loop {
            if !self.is_connected {
                break;
            }
            let packet = match self.read_packet().await {
                Ok(p) => p,
                Err(e) => {
                    if is_connection_closed(&e) {
                        self.is_connected = false;
                        break;
                    } else {
                        continue;
                    }
                }
            };
            self.handle_packet(packet).await;
        }
    }

    async fn handle_packet(&mut self, packet: InPacket) {
        log::debug!("Packet received: {:?}", packet);
        match self.client_state {
            ClientState::Status => {
                if packet != InPacket::ListPing {
                    return;
                }
                self.handle_status().await;
            }
            ClientState::Handshaking => {
                if packet == InPacket::ListPing {
                    self.handle_status().await;
                    return;
                }
                self.handle_handshaking(packet).await;
            },
            ClientState::Playing => {}
        };
    }

    // * Handlers for client statuses
    async fn handle_handshaking(&mut self, packet: InPacket) {
        match packet {
            InPacket::Handshake => {
                let packet = OutPacket::Handshake(("-").to_string());
                packet.write(&mut self.writer).await;
            },
            InPacket::Login(data) =>
                self.handle_login(data).await,
            _ => {
                self.send_kick(format!("Invalid packet: {:?}", packet).to_string()).await;
            }
        }
    }

    async fn handle_status(&mut self) {
        let message = format!("{}§{}§{}", "Powered by Rust!", 0, 20);
        self.send_kick(message).await;
    }

    // * Handlers for packets
    async fn handle_login(&mut self, packet: InLoginPacket) {
        // add player data to the client
        self.player_data = Some(NetworkPlayer {
            username: packet.username
        });

        // return the packet with entity id and current dimension
        let response = OutPacket::Login(OutLoginPacket {
            entity_id: 1,
            dimension: 0
        });
        response.write(&mut self.writer).await;
    }

    // * Used to disconnect a client
    async fn send_kick(&mut self, message: String) {
        let packet = OutPacket::Kick((message).to_string());
        packet.write(&mut self.writer).await;
        self.is_connected = false;
    }
}