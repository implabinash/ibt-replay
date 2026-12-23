mod parser;
mod ws;

use anyhow::Result;
use clap::Parser;

use parser::read_u32;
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

    let tick_rate = read_u32(&args.file, 8)?;
    let num_channels = read_u32(&args.file, 24)?;
    let channel_offset = read_u32(&args.file, 28)?;
    let single_sample_size = read_u32(&args.file, 36)?;
    let sample_offset = read_u32(&args.file, 52)?;

    println!("Tick rate: {}", tick_rate);
    println!("No. of channels: {}", num_channels);
    println!("Where channels start: {}", channel_offset);
    println!("Size of each sample: {}", single_sample_size);
    println!("Where samples start: {}", sample_offset);

    // config_ws(args).await?;
    Ok(())
}
