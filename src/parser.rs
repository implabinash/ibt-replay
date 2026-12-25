use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::time::Duration;

use anyhow::Result;

use crate::consts::*;

pub struct RequiredBuffer {
    header_buf: Vec<u8>,
    channel_buf: Vec<u8>,
    samples_buf: Vec<u8>,
}

impl RequiredBuffer {
    pub fn new(path: &str) -> Result<Self> {
        let mut file = File::open(path)?;

        let mut head_ch_buffer = [0u8; REQ_BUF_SIZE];
        file.read_exact(&mut head_ch_buffer)?;

        let mut samples_buf = Vec::<u8>::new();
        file.seek(SeekFrom::Start(SAMPLE_OFFSET))?;
        file.read_to_end(&mut samples_buf)?;

        Ok(Self {
            header_buf: head_ch_buffer[..HEADER_BUF_END].to_vec(),
            channel_buf: head_ch_buffer[CHANNEL_BUF_OFFSET..].to_vec(),
            samples_buf,
        })
    }

    pub fn header(&self) -> &[u8] {
        &self.header_buf
    }

    pub fn channel(&self) -> &[u8] {
        &self.channel_buf
    }

    pub fn samples(&self) -> &[u8] {
        &self.samples_buf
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
        let tick_rate = buf_to_u32(&buffer[TICK_RATE_BUF.0..TICK_RATE_BUF.1]);
        let num_channels = buf_to_u32(&buffer[NUM_CHANNELS_BUF.0..NUM_CHANNELS_BUF.1]);
        let channel_offset = buf_to_u32(&buffer[CHANNEL_OFFSET_BUF.0..CHANNEL_OFFSET_BUF.1]);
        let single_sample_size = buf_to_u32(&buffer[SAMPLE_SIZE_BUF.0..SAMPLE_SIZE_BUF.1]);
        let sample_offset = buf_to_u32(&buffer[SAMPLE_OFFSET_BUF.0..SAMPLE_OFFSET_BUF.1]);

        Self {
            tick_rate,
            num_channels,
            channel_offset,
            single_sample_size,
            sample_offset,
        }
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
    pub fn new(buffer: &[u8]) -> Self {
        let d_type = buf_to_u32(&buffer[..C_TYPE_BUF.1]);
        let offset = buf_to_u32(&buffer[OFFSET_BUF.0..OFFSET_BUF.1]) as usize;
        let count = buf_to_u32(&buffer[COUNT_BUF.0..COUNT_BUF.1]);
        let name = buf_to_string(&buffer[NAME_BUF.0..NAME_BUF.1]);
        let desc = buf_to_string(&buffer[DESC_BUF.0..DESC_BUF.1]);
        let unit = buf_to_string(&buffer[UNIT_BUF.0..UNIT_BUF.1]);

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
pub struct Frame {
    pub due: Duration,
    pub t: f64,
    pub speed: f32,
    pub brake: f32,
}

impl Frame {
    pub fn new(buffer: &[u8], session: &Channel, speed: &Channel, brake: &Channel) -> Self {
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
