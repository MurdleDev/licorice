use minecraft::util::java::{AsyncReadJavaExt, AsyncWriteJavaExt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientState {
    Handshaking,
    Status,
    Playing
}

#[derive(PartialEq, Debug)]
pub enum InPacket {
    ListPing,
    Handshake,
    Kick,
    Login(InLoginPacket),
    Unknown(u8),
}

pub enum OutPacket {
    Kick(String),
    Handshake(String),
    Login(OutLoginPacket)
}

impl InPacket {
    pub async fn read(id: u8, reader: &mut impl AsyncReadJavaExt) -> Self {
        match id {
            0x01 => Self::Login(InLoginPacket {
                protocol_version: reader.read_int().await.unwrap(),
                username: reader.read_string16().await.unwrap()
            }),
            0x02 => Self::Handshake,
            0xFE => Self::ListPing,
            0xFF => Self::Kick,
            _ => Self::Unknown(id),
        }
    }
}

impl OutPacket {
    pub async fn write(&self, writer: &mut impl AsyncWriteJavaExt) {
        match &self {
            OutPacket::Kick(data) => {
                writer.write_u8(255).await.unwrap();
                writer.write_string16(data.as_str()).await.unwrap(); // kick reason
            },
            OutPacket::Handshake(data) => {
                writer.write_u8(2).await.unwrap();
                writer.write_string16(data.as_str()).await.unwrap();
            },
            OutPacket::Login(data) => {
                writer.write_u8(1).await.unwrap();
                writer.write_int(data.entity_id).await.unwrap(); // entity id
                writer.write_string16("").await.unwrap(); // unused
                writer.write_long(0).await.unwrap(); // client seed, wiki says it is unused
                writer.write_byte(data.dimension).await.unwrap(); // current dimension
            }
            //_ => {}
        }
        writer.flush().await.unwrap();
    }
}

#[derive(PartialEq, Debug)]
pub struct InLoginPacket {
    pub protocol_version: i32,
    pub username: String
}

#[derive(PartialEq, Debug)]
pub struct OutLoginPacket {
    pub entity_id: i32,
    pub dimension: i8
}