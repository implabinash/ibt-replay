use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};

use crate::consts::*;

pub struct Ibt {
    data: Vec<u8>,
}

impl Ibt {
    const HEADER: Range<usize> = 0..143;
    const CHANNEL_SIZE: usize = 144;

    pub fn open(path: &Path) -> Result<Self> {
        let data = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
        Ok(Self { data })
    }

    pub fn parse(self) -> (u32, Vec<Channel>, Vec<Sample>) {
        let header = Header::get_header(&self.data[Self::HEADER]);
        let channels = self.data
            [header.channel_offset as usize..header.num_channels as usize * CHANNEL_SIZE]
            .chunks_exact(Self::CHANNEL_SIZE)
            .map(Channel::get_channel)
            .collect::<Vec<Channel>>();

        let session_ch = Self::get_channel_by_name(&channels, "SessionTime");
        let speed_ch = Self::get_channel_by_name(&channels, "Speed");
        let brake_ch = Self::get_channel_by_name(&channels, "Brake");

        // TODO: implement req_channels and return it

        let samples = self.data[header.sample_offset as usize..]
            .chunks_exact(header.sample_size as usize)
            .map(|buf| Sample::get_sample(buf, session_ch, speed_ch, brake_ch))
            .collect::<Vec<Sample>>();

        (header.tick_rate, channels, samples)
    }

    fn get_channel_by_name<'a>(channels: &'a [Channel], name: &'a str) -> &'a Channel {
        channels
            .iter()
            .find(|c| c.name == name)
            .expect(format!("Don't have a {} channel", name).as_str())
    }
}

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

    fn get_size(&self) -> usize {
        match self {
            Self::Char | Self::Bool => 1,
            Self::Int | Self::BitField | Self::Float => 4,
            Self::Double => 8,
        }
    }
}

struct Channel {
    d_type: u32,
    offset: usize,
    count: u32,
    name: String,
    desc: String,
    unit: String,
}

impl Channel {
    const C_TYPE: usize = 0;
    const OFFSET: usize = 4;
    const COUNT: usize = 8;
    const NAME: Range<usize> = 16..48;
    const DESC: Range<usize> = 48..112;
    const UNIT: Range<usize> = 112..144;

    fn get_channel(buf: &[u8]) -> Self {
        let d_type = buf_to_u32(&buf, Self::C_TYPE);
        let offset = buf_to_u32(&buf, Self::OFFSET) as usize;
        let count = buf_to_u32(&buf, Self::COUNT);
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

    fn get_size(&self) -> usize {
        DataType::get_type(self.d_type)
            .expect("Invalid data type")
            .get_size()
    }
}

struct Sample {
    due: Duration,
    t: f64,
    speed: f64,
    brake: f64,
}

impl Sample {
    fn get_sample(buffer: &[u8], session: &Channel, speed: &Channel, brake: &Channel) -> Self {
        let session_size = session.get_size();
        let speed_size = speed.get_size();
        let brake_size = brake.get_size();

        let t = buf_to_f64(&buffer[session.offset..session.offset + session_size]);
        let speed = buf_to_f64(&buffer[speed.offset..speed.offset + speed_size]);
        let brake = buf_to_f64(&buffer[brake.offset..brake.offset + brake_size]);

        Self {
            due: Duration::from_secs_f64(0.0),
            t,
            speed,
            brake,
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

fn buf_to_f64(buf: &[u8]) -> f64 {
    if buf.len() == 4 {
        return f32::from_le_bytes(buf.try_into().expect("slice must be 4 bytes")) as f64;
    }
    f64::from_le_bytes(buf.try_into().expect("slice must be 8 bytes"))
}

fn buf_to_string(buffer: &[u8]) -> String {
    let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
    String::from_utf8(buffer[..end].to_vec()).expect("Invalid UTF-8")
}
