mod consts;
mod message;
mod parser;
mod ws;

use anyhow::Result;
use clap::Parser;

use consts::*;
use message::Message;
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

    let req_channels: Vec<Channel> = channels
        .iter()
        .filter(|c| REQ_CHANNELS.contains(&c.name.as_str()))
        .cloned()
        .collect();

    let hello = Message::hello(header.tick_rate, &req_channels);

    println!("{:#?}", req_channels);

    config_ws(args, hello.to_string()?).await?;
    Ok(())
}
