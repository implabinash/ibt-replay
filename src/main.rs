mod parser;
mod ws;

use anyhow::Result;
use clap::Parser;

use parser::read_tickrate;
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

    println!("{:?}", read_tickrate()?);

    config_ws(args).await?;
    Ok(())
}
