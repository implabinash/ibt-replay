mod config;
mod windows;

use anyhow::Result;
use clap::Parser;
use serde::Serialize;

use std::fs;
use std::path::PathBuf;

use crate::config::Config;
use crate::windows::Window;
use ibt_replay::laps;
use ibt_replay::parser::Ibt;

#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    path: PathBuf,

    #[arg(short, long, default_value = "src/bin/eval/config.toml")]
    config: PathBuf,
}

#[derive(Serialize)]
struct LapWindows<'a> {
    lap: usize,
    windows: Vec<&'a Window>,
}

fn main() -> Result<()> {
    let args: Cli = Cli::parse();
    let config = Config::load(&args.config)?;

    let (_tick_rate, _channels, samples) = Ibt::open(&args.path)?.parse();

    let laps = laps::find_laps(&samples);
    let windows = windows::find_windows(&samples, &laps, &config);
    println!("{:?}", windows);

    let per_lap: Vec<LapWindows> = laps
        .iter()
        .map(|lap| LapWindows {
            lap: lap.number,
            windows: windows.iter().filter(|w| w.lap == lap.number).collect(),
        })
        .collect();
    let json = serde_json::to_string_pretty(&per_lap)?;
    fs::write("src/bin/eval/windows.json", json)?;

    Ok(())
}
