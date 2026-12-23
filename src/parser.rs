use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use anyhow::Result;

pub fn read_u32(path: &str, offset: u64) -> Result<u32> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;

    let mut buffer = [0u8; 4];
    file.read_exact(&mut buffer)?;
    
    Ok(u32::from_le_bytes(buffer))
}

