use std::io::Write;
use flate2::{write::ZlibEncoder, Compression};
use nbt::{Blob, NBTWrite};

pub struct Chunk {
    pub data: Blob, // TODO: Actually parse chunk's data into a struct
    pub x: u32,
    pub z: u32
}

impl Chunk {
    // * Returns the compressed NBT data of the chunk
    pub fn get_compressed_data(&self) -> Result<Vec<u8>, std::io::Error> {
        let binary_data = &self.data.bytes().unwrap();
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(binary_data)?;
        Ok(encoder.finish()?)
    }
}