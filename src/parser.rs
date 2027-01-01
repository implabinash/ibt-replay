use std::collections::HashMap;
use std::fs;
use std::ops::Range;
use std::path::Path;

use anyhow::{Context, Result};

pub struct Ibt {
    data: Vec<u8>,
}

impl Ibt {
    const HEADER: Range<usize> = 0..144;
    const CHANNEL_SIZE: usize = 144;

    const REQ_CHANNELS: [&str; 12] = [
        "SessionTime",
        "Lap",
        "LapDistPct",
        "Speed",
        "Throttle",
        "Brake",
        "SteeringWheelAngle",
        "Gear",
        "RPM",
        "LatAccel",
        "LongAccel",
        "OnPitRoad",
    ];

    pub fn open(path: &Path) -> Result<Self> {
        let data = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
        Ok(Self { data })
    }

    pub fn parse(self) -> (u32, Vec<Channel>, Vec<Sample>) {
        let header = Header::get_header(&self.data[Self::HEADER]);

        let start = header.channel_offset as usize;
        let end = start + header.num_channels as usize * Self::CHANNEL_SIZE;
        let channels = self.data[start..end]
            .chunks_exact(Self::CHANNEL_SIZE)
            .map(Channel::get_channel)
            .collect::<Vec<Channel>>();

        let req_channels = channels
            .iter()
            .filter(|c| Self::REQ_CHANNELS.contains(&c.name.as_str()))
            .cloned()
            .collect::<Vec<Channel>>();

        let samples = self.data[header.sample_offset as usize..]
            .chunks_exact(header.sample_size as usize)
            .map(|buf| Sample::get_sample(buf, &req_channels))
            .collect::<Vec<Sample>>();

        (header.tick_rate, req_channels, samples)
    }
}

#[allow(dead_code)]
struct Header {
    tick_rate: u32,
    num_channels: u32,
    channel_offset: u32,
    sample_size: u32,
    sample_offset: u32,
    num_samples: u32,
}

impl Header {
    const TICK_RATE: usize = 8;
    const NUM_CHANNELS: usize = 24;
    const CHANNEL_OFFSET: usize = 28;
    const SAMPLE_SIZE: usize = 36;
    const SAMPLE_OFFSET: usize = 52;
    const NUM_SAMPLES: usize = 140;

    fn get_header(buf: &[u8]) -> Self {
        let tick_rate = buf_to_u32(buf, Self::TICK_RATE);
        let num_channels = buf_to_u32(buf, Self::NUM_CHANNELS);
        let channel_offset = buf_to_u32(buf, Self::CHANNEL_OFFSET);
        let sample_size = buf_to_u32(buf, Self::SAMPLE_SIZE);
        let sample_offset = buf_to_u32(buf, Self::SAMPLE_OFFSET);
        let num_samples = buf_to_u32(buf, Self::NUM_SAMPLES);

        Self {
            tick_rate,
            num_channels,
            channel_offset,
            sample_size,
            sample_offset,
            num_samples,
        }
    }
}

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
}

#[allow(dead_code)]
#[derive(Clone)]
pub struct Channel {
    d_type: u32,
    offset: usize,
    count: u32,
    pub name: String,
    desc: String,
    pub unit: String,
}

impl Channel {
    const C_TYPE: usize = 0;
    const OFFSET: usize = 4;
    const COUNT: usize = 8;
    const NAME: Range<usize> = 16..48;
    const DESC: Range<usize> = 48..112;
    const UNIT: Range<usize> = 112..144;

    fn get_channel(buf: &[u8]) -> Self {
        let d_type = buf_to_u32(buf, Self::C_TYPE);
        let offset = buf_to_u32(buf, Self::OFFSET) as usize;
        let count = buf_to_u32(buf, Self::COUNT);
        let name = buf_to_string(&buf[Self::NAME]);
        let desc = buf_to_string(&buf[Self::DESC]);
        let unit = buf_to_string(&buf[Self::UNIT]);

        Self {
            d_type,
            offset,
            count,
            name,
            desc,
            unit,
        }
    }

    fn read(&self, frame: &[u8]) -> f64 {
        let bytes = &frame[self.offset..];

        match DataType::get_type(self.d_type).expect("Invalid data type") {
            DataType::Char | DataType::Bool => bytes[0] as f64,
            DataType::Int => i32::from_le_bytes(bytes[..4].try_into().unwrap()) as f64,
            DataType::BitField => buf_to_u32(bytes, 0) as f64,
            DataType::Float => f32::from_le_bytes(bytes[..4].try_into().unwrap()) as f64,
            DataType::Double => f64::from_le_bytes(bytes[..8].try_into().unwrap()),
        }
    }
}

#[derive(Debug)]
pub struct Sample {
    pub t: f64,
    pub channels: HashMap<String, f64>,
}

impl Sample {
    fn get_sample(frame: &[u8], channels: &[Channel]) -> Self {
        let values: HashMap<String, f64> = channels
            .iter()
            .map(|c| (c.name.clone(), c.read(frame)))
            .collect();

        Self {
            t: values["SessionTime"],
            channels: values,
        }
    }
}

fn buf_to_u32(buffer: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(
        buffer[offset..offset + 4]
            .try_into()
            .expect("slice must be 4 bytes"),
    )
}

fn buf_to_string(buffer: &[u8]) -> String {
    let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    String::from_utf8(buffer[..end].to_vec()).expect("Invalid UTF-8")
}
