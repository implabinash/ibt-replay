use anyhow::Result;
use serde::Serialize;

use crate::Channel;

#[derive(Debug, Serialize)]
struct ChannelInfo {
    name: String,
    unit: String,
}

impl From<&Channel> for ChannelInfo {
    fn from(c: &Channel) -> Self {
        Self {
            name: c.name.clone(),
            unit: c.unit.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
struct V {
    speed: f64,
    brake: f64,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Msg {
    Hello {
        tick_rate: u32,
        speed: f64,
        channels_info: Vec<ChannelInfo>,
    },
    Frame {
        seq: u32,
        t: f64,
        v: V,
    },
    End,
}

impl Msg {
    pub fn hello(tick_rate: u32, speed: f64, channels: &[Channel]) -> Self {
        Self::Hello {
            tick_rate,
            speed,
            channels_info: channels.iter().map(ChannelInfo::from).collect(),
        }
    }

    pub fn frame(seq: u32, t: f64, speed: f64, brake: f64) -> Self {
        Self::Frame {
            seq,
            t,
            v: V { speed, brake },
        }
    }

    pub fn end() -> Self {
        Self::End
    }

    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string(self)?)
    }
}
