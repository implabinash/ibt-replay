mod message;
mod ws;

use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

use ibt_replay::laps;
use ibt_replay::parser::Ibt;
use message::Reply;
use ws::config_ws;

const DEFAULT_PORT: u32 = 9000;
const DEFAULT_SPEED: f64 = 1.0;

#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    path: PathBuf,

    #[arg(short, long, default_value_t = DEFAULT_PORT)]
    port: u32,

    #[arg(short, long, default_value_t = DEFAULT_SPEED)]
    speed: f64,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Cli = Cli::parse();

    let (tick_rate, channels, samples) = Ibt::open(&args.path)?.parse();

    for lap in laps::find_laps(&samples).iter().filter(|lap| lap.complete) {
        println!("{lap}");
    }

    let reply = Reply::construct(tick_rate, args.speed, channels, samples)?;

    config_ws(args, reply).await?;

    Ok(())
}
