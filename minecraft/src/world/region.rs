// * Functions for reading and parsing mcregion files
// * Implemented based on https://minecraft.wiki/w/Region_file_format
use std::io::{Read, SeekFrom};
use flate2::read::ZlibDecoder;
use tokio::{fs::File, io::{AsyncReadExt, AsyncSeekExt}};
use nbt::{Blob, NBTRead};
use crate::world::chunk::Chunk;

#[derive(Debug)]
pub enum RegionError {
    ChunkNotFound,
    BadCompression,
    BadChunkData,
    IoError(std::io::Error),
}

#[repr(u8)]
enum Compression {
    GZip = 1,
    Zlib = 2,
}

impl From<std::io::Error> for RegionError {
    fn from(err: std::io::Error) -> Self {
        RegionError::IoError(err)
    }
}

pub struct Region {
    pub data: File,
    pub file_name: String,
}

impl Region {
    // * Open a region file
    pub async fn open(file_name: &str) -> std::io::Result<Self> {
        let data = File::open(file_name).await?;
        Ok(Self { file_name: file_name.to_string(), data })
    }

    // * Get the header offset for a chunk
    fn header_offset(x: u32, z: u32) -> u32 {
        4 * ((x & 31) + (z & 31) * 32)
    }

    // * Returns the chunk's location in the region file
    async fn chunk_location(&mut self, x: u32, z: u32) -> Result<(u32, u8), RegionError> {
        let start = Region::header_offset(x, z);
        self.data.seek(SeekFrom::Start(start as u64)).await?;

        let mut table = [0u8; 4];
        self.data.read_exact(&mut table).await?;

        let offset = u32::from_be_bytes([0, table[0], table[1], table[2]]);
        if offset == 0 {
            return Err(RegionError::ChunkNotFound);
        }

        Ok((offset, table[3]))
    }

    // * Decompress chunk data
    fn read_compressed_data(data: &[u8]) -> Result<Vec<u8>, RegionError> {
        let mut decoder = ZlibDecoder::new(data);
        let mut output = Vec::new();
        decoder.read_to_end(&mut output).map_err(|_| RegionError::BadChunkData)?;
        Ok(output)
    }

    // * Retrieve a chunk by its coordinates
    pub async fn get_chunk(&mut self, x: u32, z: u32) -> Result<Chunk, RegionError> {
        let (chunk_offset, _) = self.chunk_location(x, z).await?;
        let start = chunk_offset * 4096;
        self.data.seek(SeekFrom::Start(start as u64)).await?;

        let mut header = [0u8; 5];
        self.data.read_exact(&mut header).await?;

        let chunk_length = u32::from_be_bytes(header[0..4].try_into().unwrap());
        let compression = header[4];

        if chunk_length > 1024 * 1024 {
            return Err(RegionError::BadChunkData);
        }
        if compression != Compression::Zlib as u8 {
            return Err(RegionError::BadCompression);
        }

        let mut buffer = vec![0u8; 4 + chunk_length as usize];
        self.data.read_exact(&mut buffer).await?;

        let decompressed = Region::read_compressed_data(&buffer[5..])?;
        let nbt_data = Blob::from_bytes(decompressed).map_err(|_| RegionError::BadChunkData)?;
        Ok(Chunk { data: nbt_data, x, z })
    }
}