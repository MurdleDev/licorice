use std::path::{Path, PathBuf};
use nbt::{decode, Blob, NBTRead};
use serde::{Deserialize, Serialize};
use tokio::fs;

pub mod region;
pub mod chunk;

#[derive(Debug, Serialize, Deserialize)]
pub struct LevelData {
    #[serde(rename = "Data")]
    pub data: String,
    #[serde(rename = "RandomSeed")]
    pub random_seed: i64,
    #[serde(rename = "SpawnY")]
    pub spawn_y: i32,
    #[serde(rename = "rainTime")]
    pub rain_time: i32,
    #[serde(rename = "thunderTime")]
    pub thunder_time: i32,
    #[serde(rename = "SpawnZ")]
    pub spawn_z: i32,
    #[serde(rename = "SpawnX")]
    pub spawn_x: i32,
    #[serde(rename = "raining")]
    pub raining: i8,
    #[serde(rename = "Time")]
    pub time: i64,
    #[serde(rename = "thundering")]
    pub thundering: i8,
    #[serde(rename = "version")]
    pub version: i32,
    #[serde(rename = "LastPlayed")]
    pub last_played: i64,
    #[serde(rename = "LevelName")]
    pub level_name: String,
    #[serde(rename = "SizeOnDisk")]
    pub size_on_disk: i64,
}

#[derive(Debug)]
pub enum WorldError {
    InvalidSettings
}

pub struct World {
    path: PathBuf,
    regions: Vec<(i32, i32)>,
    settings: LevelData
}

impl World {
    // * Parse the file name of a region file
    fn parse_region_name(filename: &str) -> Option<(i32, i32)> {
        let name = filename.strip_suffix(".mcr")?;
        let coords = name.strip_prefix("r.")?;

        let mut parts = coords.split('.');
        let x = parts.next()?.parse::<i32>().ok()?;
        let z = parts.next()?.parse::<i32>().ok()?;

        Some((x, z))
    }

    // * Parse all region files in a folder
    async fn parse_region_files<P: AsRef<Path>>(path: P) -> std::io::Result<Vec<(i32, i32)>> {
        let mut region_files = fs::read_dir(path).await?;
        let mut regions: Vec<(i32, i32)> = Vec::new();

        while let Ok(Some(entry)) = region_files.next_entry().await {
            let r = entry.file_name().into_string().unwrap();
            match World::parse_region_name(&r) {
                Some(v) => regions.push(v),
                None => continue,
            }
        }
        
        Ok(regions)
    }

    // * Parses the level format that contains world settings
    fn parse_level_format(data: &[u8]) -> Result<LevelData, WorldError> {
        let blob = Blob::from_bytes(data).map_err(|_| WorldError::InvalidSettings)?;
        decode::<LevelData>(blob).map_err(|_| WorldError::InvalidSettings)
    }

    // * Open a world folder
    pub async fn open(path: &str) -> std::io::Result<Self> {
        let world_folder = Path::new(path);
        let settings = fs::read(world_folder.join("level.dat")).await?;
        let region_folder = world_folder.join("region");

        Ok(Self {
            path: world_folder.to_path_buf(),
            regions: World::parse_region_files(region_folder).await?,
            settings: World::parse_level_format(&settings).unwrap()
        })
    }
}