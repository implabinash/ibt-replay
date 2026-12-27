use std::time::Duration;

use anyhow::{Context, Result};
use serde::Serialize;

use crate::parser::{Channel, Sample};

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

#[derive(Serialize)]
struct V {
    speed: f64,
    brake: f64,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Message {
    Hello {
        tick_rate: u32,
        speed: f64,
        channels: Vec<ChannelInfo>,
    },
    Frame {
        seq: usize,
        t: f64,
        v: V,
    },
    End,
}

impl Message {
    fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string(self)?)
    }
}

pub struct Frame {
    pub due: Duration,
    pub json: String,
}

pub struct Reply {
    pub hello: String,
    pub frames: Vec<Frame>,
    pub end: String,
}

impl Reply {
    pub fn construct(
        tick_rate: u32,
        speed: f64,
        channels: Vec<Channel>,
        samples: Vec<Sample>,
    ) -> Result<Self> {
        let t_0 = samples.first().context("no samples to replay")?.t;

        let hello = Message::Hello {
            tick_rate,
            speed,
            channels: channels.iter().map(ChannelInfo::from).collect(),
        }
        .to_json()?;

        let frames = samples
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let due = Duration::try_from_secs_f64((s.t - t_0) / speed)?;
                let json = Message::Frame {
                    seq: i,
                    t: s.t,
                    v: V {
                        speed: s.speed,
                        brake: s.brake,
                    },
                }
                .to_json()?;

                Ok(Frame { due, json })
            })
            .collect::<Result<Vec<_>>>()?;

        let end = Message::End.to_json()?;

        Ok(Self { hello, frames, end })
    }
}
