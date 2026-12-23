mod parser;
mod ws;

use anyhow::Result;
use clap::Parser;

use parser::{Channel, Header, RequiredBuffer};
use ws::config_ws;

#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    file: String,

    #[arg(short, long, default_value_t = 9000)]
    port: u32,

    #[arg(short, long, default_value_t = 1.0)]
    speed: f32,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Cli = Cli::parse();

    let req_buf = RequiredBuffer::new(&args.file)?;
    let header = Header::new(&req_buf.header());

    let mut channels: Vec<Channel> = req_buf
        .channel()
        .chunks_exact(144)
        .map(Channel::new)
        .collect();

    println!("{:?}", header);
    println!("{:?}", channels.len());

    // config_ws(args).await?;
    Ok(())
}
