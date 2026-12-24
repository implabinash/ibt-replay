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
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Message {
    Hello {
        tick_rate: u32,
        channels_info: Vec<ChannelInfo>,
    },
    End,
}

impl Message {
    pub fn hello(tick_rate: u32, channels: &[Channel]) -> Self {
        Self::Hello {
            tick_rate,
            channels_info: channels.iter().map(ChannelInfo::from).collect(),
        }
    }

    pub fn end() -> Self {
        Self::End
    }

    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string(self)?)
    }
}
