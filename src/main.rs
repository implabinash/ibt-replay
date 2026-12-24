mod consts;
mod parser;
mod ws;

use anyhow::Result;
use clap::Parser;

use consts::*;
use parser::{Channel, Header, RequiredBuffer};
use ws::config_ws;

#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    file: String,

    #[arg(short, long, default_value_t = DEFAULT_PORT)]
    port: u32,

    #[arg(short, long, default_value_t = DEFAULT_SPEED)]
    speed: f32,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Cli = Cli::parse();

    let req_buf = RequiredBuffer::new(&args.file)?;
    let header = Header::new(&req_buf.header());
    let mut channels: Vec<Channel> = req_buf
        .channel()
        .chunks_exact(CHANNEL_SIZE)
        .map(Channel::new)
        .collect();

    let lat_accel: Vec<&Channel> = channels.iter().filter(|c| c.name == "LatAccel").collect();
    println!("{:?}", lat_accel);

    println!("{:?}", header);
    println!("{:?}", channels.len());

    // config_ws(args).await?;
    Ok(())
}
