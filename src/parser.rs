use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use anyhow::Result;

const PATH: &str = "data/specracer_tsukuba.ibt";

pub fn read_tickrate() -> Result<u32> {
    let mut file = File::open(PATH)?;
    file.seek(SeekFrom::Start(8))?;

    let mut buffer = [0u8; 4];
    file.read_exact(&mut buffer)?;

    let tickrate = u32::from_le_bytes(buffer);

    return Ok(tickrate);
}
