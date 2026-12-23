use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use anyhow::Result;

pub struct RequiredBuffer {
    header_buf: Vec<u8>,
    channel_buf: Vec<u8>,
}

impl RequiredBuffer {
    pub fn new(path: &str) -> Result<Self> {
        let mut file = File::open(path)?;
        let mut buffer = [0u8; 39_888];
        file.read_exact(&mut buffer)?;

        Ok(Self {
            header_buf: buffer[..112].to_vec(),
            channel_buf: buffer[144..].to_vec(),
        })
    }

    pub fn header(&self) -> &[u8] {
        &self.header_buf
    }

    pub fn channel(&self) -> &[u8] {
        &self.channel_buf
    }
}

#[derive(Debug)]
pub struct Header {
    pub tick_rate: u32,
    pub num_channels: u32,
    pub channel_offset: u32,
    pub single_sample_size: u32,
    pub sample_offset: u32,
}

impl Header {
    pub fn new(buffer: &[u8]) -> Self {
        let tick_rate = buf_to_u32(&buffer[8..12]);
        let num_channels = buf_to_u32(&buffer[24..28]);
        let channel_offset = buf_to_u32(&buffer[28..32]);
        let single_sample_size = buf_to_u32(&buffer[36..40]);
        let sample_offset = buf_to_u32(&buffer[52..56]);

        Self {
            tick_rate,
            num_channels,
            channel_offset,
            single_sample_size,
            sample_offset,
        }
    }
}

#[derive(Debug)]
pub struct Channel {
    c_type: u32,
    offset: u32,
    count: u32,
    name: String,
    desc: String,
    unit: String,
}

impl Channel {
    pub fn new(buffer: &[u8]) -> Self {
        let c_type = buf_to_u32(&buffer[..4]);
        let offset = buf_to_u32(&buffer[4..8]);
        let count = buf_to_u32(&buffer[8..12]);
        let name = buf_to_string(&buffer[16..48]);
        let desc = buf_to_string(&buffer[48..112]);
        let unit = buf_to_string(&buffer[112..144]);

        Self {
            c_type,
            offset,
            count,
            name,
            desc,
            unit,
        }
    }
}

fn buf_to_u32(buffer: &[u8]) -> u32 {
    u32::from_le_bytes(buffer.try_into().expect("slice must be 4 bytes"))
}

fn buf_to_string(buffer: &[u8]) -> String {
    let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    String::from_utf8(buffer[..end].to_vec()).expect("Invalid UTF-8")
}
