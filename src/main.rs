mod consts;
mod message;
mod parser;
mod ws;

use std::time::Duration;

use anyhow::Result;
use clap::Parser;

use consts::*;
use message::Msg;
use parser::{Channel, Header, Sample};
use ws::config_ws;

#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    file: String,

    #[arg(short, long, default_value_t = DEFAULT_PORT)]
    port: u32,

    #[arg(short, long, default_value_t = DEFAULT_SPEED)]
    speed: f64,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Cli = Cli::parse();

    let header = Header::get_header(&args.file)?;
    let channels: Vec<Channel> = Channel::get_channels(
        &args.file,
        header.channel_offset as u64,
        header.num_channels as usize,
    )?;

    let session_ch = channels
        .iter()
        .find(|c| c.name == "SessionTime")
        .expect("Don't have a session time channel");
    let speed_ch = channels
        .iter()
        .find(|c| c.name == "Speed")
        .expect("Don't have a speed channel");
    let brake_ch = channels
        .iter()
        .find(|c| c.name == "Brake")
        .expect("Don't have a brake channel");

    let mut samples: Vec<Sample> = Sample::get_samples(
        &args.file,
        header.sample_offset as u64,
        header.sample_size as usize,
        &session_ch,
        &speed_ch,
        &brake_ch,
    )?;

    let t_0 = samples[0].t;

    samples
        .iter_mut()
        .for_each(|s| s.due = Duration::from_secs_f64((s.t - t_0) / args.speed));

    let req_channels: Vec<Channel> = channels
        .iter()
        .filter(|c| REQ_CHANNELS.contains(&c.name.as_str()))
        .cloned()
        .collect();

    let hello = Msg::hello(header.tick_rate, &req_channels);

    config_ws(args, hello.to_json()?, samples).await?;
    Ok(())
}
