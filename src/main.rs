mod consts;
mod message;
mod parser;
mod ws;

use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

use consts::*;
use message::Msg;
use parser::Ibt;
use ws::config_ws;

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

    let hello = Msg::hello(tick_rate, &channels);

    config_ws(args, hello.to_json()?, samples).await?;
    Ok(())
}
