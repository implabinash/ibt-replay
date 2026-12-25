use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::time::Duration;

use anyhow::Result;

use crate::consts::*;

#[derive(Debug, Copy, Clone)]
pub struct Header {
    pub tick_rate: u32,
    pub num_channels: u32,
    pub channel_offset: u32,
    pub sample_size: u32,
    pub sample_offset: u32,
}

impl Header {
    pub fn get_header(path: &str) -> Result<Self> {
        let req_buf = get_req_buf(path, 0, Some(HEADER_SIZE))?;

        let tick_rate = buf_to_u32(&req_buf[TICK_RATE_BUF.0..TICK_RATE_BUF.1]);
        let num_channels = buf_to_u32(&req_buf[NUM_CHANNELS_BUF.0..NUM_CHANNELS_BUF.1]);
        let channel_offset = buf_to_u32(&req_buf[CHANNEL_OFFSET_BUF.0..CHANNEL_OFFSET_BUF.1]);
        let sample_size = buf_to_u32(&req_buf[SAMPLE_SIZE_BUF.0..SAMPLE_SIZE_BUF.1]);
        let sample_offset = buf_to_u32(&req_buf[SAMPLE_OFFSET_BUF.0..SAMPLE_OFFSET_BUF.1]);

        Ok(Self {
            tick_rate,
            num_channels,
            channel_offset,
            sample_size,
            sample_offset,
        })
    }
}

#[derive(Debug, Clone)]
enum DataType {
    Char,
    Bool,
    Int,
    BitField,
    Float,
    Double,
}

impl DataType {
    fn get_type(d_type: u32) -> Option<Self> {
        match d_type {
            0 => Some(Self::Char),
            1 => Some(Self::Bool),
            2 => Some(Self::Int),
            3 => Some(Self::BitField),
            4 => Some(Self::Float),
            5 => Some(Self::Double),
            _ => None,
        }
    }

    fn get_size(&self) -> usize {
        match self {
            Self::Char | Self::Bool => 1,
            Self::Int | Self::BitField | Self::Float => 4,
            Self::Double => 8,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Channel {
    pub d_type: u32,
    pub offset: usize,
    pub count: u32,
    pub name: String,
    pub desc: String,
    pub unit: String,
}

impl Channel {
    pub fn get_channels(path: &str, offset: u64, num_channels: usize) -> Result<Vec<Self>> {
        let req_buf = get_req_buf(path, offset, Some(num_channels * CHANNEL_SIZE))?;
        let all_channels = req_buf
            .chunks_exact(CHANNEL_SIZE)
            .map(Self::parse_channel)
            .collect::<Vec<Self>>();

        Ok(all_channels)
    }

    fn parse_channel(buf: &[u8]) -> Self {
        let d_type = buf_to_u32(&buf[..C_TYPE_BUF.1]);
        let offset = buf_to_u32(&buf[OFFSET_BUF.0..OFFSET_BUF.1]) as usize;
        let count = buf_to_u32(&buf[COUNT_BUF.0..COUNT_BUF.1]);
        let name = buf_to_string(&buf[NAME_BUF.0..NAME_BUF.1]);
        let desc = buf_to_string(&buf[DESC_BUF.0..DESC_BUF.1]);
        let unit = buf_to_string(&buf[UNIT_BUF.0..UNIT_BUF.1]);

        Self {
            d_type,
            offset,
            count,
            name,
            desc,
            unit,
        }
    }

    pub fn get_size(&self) -> usize {
        DataType::get_type(self.d_type)
            .expect("Invalid data type")
            .get_size()
    }
}

#[derive(Debug, Clone)]
pub struct Sample {
    pub due: Duration,
    pub t: f64,
    pub speed: f32,
    pub brake: f32,
}

impl Sample {
    pub fn get_samples(
        path: &str,
        offset: u64,
        sample_size: usize,
        session: &Channel,
        speed: &Channel,
        brake: &Channel,
    ) -> Result<Vec<Sample>> {
        let req_buf = get_req_buf(path, offset, None)?;
        let samples = req_buf
            .chunks_exact(sample_size)
            .map(|buf| Self::parse_sample(buf, session, speed, brake))
            .collect::<Vec<Sample>>();
        Ok(samples)
    }

    pub fn parse_sample(
        buffer: &[u8],
        session: &Channel,
        speed: &Channel,
        brake: &Channel,
    ) -> Self {
        let session_size = session.get_size();
        let speed_size = speed.get_size();
        let brake_size = brake.get_size();

        let t = buf_to_f64(&buffer[session.offset..session.offset + session_size]);
        let speed = buf_to_f32(&buffer[speed.offset..speed.offset + speed_size]);
        let brake = buf_to_f32(&buffer[brake.offset..brake.offset + brake_size]);

        Self {
            due: Duration::from_secs_f64(0.0),
            t,
            speed,
            brake,
        }
    }
}

fn get_req_buf(path: &str, offset: u64, size: Option<usize>) -> Result<Vec<u8>> {
    let mut file = File::open(path)?;

    if offset != 0 {
        file.seek(SeekFrom::Start(offset))?;
    }

    match size {
        Some(len) => {
            let mut buf = vec![0; len];
            file.read_exact(&mut buf)?;
            Ok(buf)
        }
        None => {
            let mut buf = Vec::<u8>::new();
            file.read_to_end(&mut buf)?;
            Ok(buf)
        }
    }
}

fn buf_to_u32(buffer: &[u8]) -> u32 {
    u32::from_le_bytes(buffer.try_into().expect("slice must be 4 bytes"))
}

fn buf_to_f32(buffer: &[u8]) -> f32 {
    f32::from_le_bytes(buffer.try_into().expect("slice must be 4 bytes"))
}

fn buf_to_f64(buffer: &[u8]) -> f64 {
    f64::from_le_bytes(buffer.try_into().expect("slice must be 8 bytes"))
}

fn buf_to_string(buffer: &[u8]) -> String {
    let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    String::from_utf8(buffer[..end].to_vec()).expect("Invalid UTF-8")
}
