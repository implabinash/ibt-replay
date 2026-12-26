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
pub struct Msg {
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
    pub fn construct(rick_rate: usize, channels: Vec<Channel>, samples: Vec<Sample>) -> Self {

    }
}
