mod baselines;
mod config;
mod file;
mod plot;
mod score;
mod windows;

use anyhow::Result;
use clap::Parser;

use std::path::PathBuf;

use ibt_replay::laps;
use ibt_replay::parser::Ibt;

use crate::config::Config;
use crate::windows::Window;

#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    path: PathBuf,

    #[arg(short, long, default_value = "src/bin/eval/config.toml")]
    config: PathBuf,

    #[arg(long)]
    callouts: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args: Cli = Cli::parse();
    let config = Config::load(&args.config)?;

    let (_tick_rate, _channels, samples) = Ibt::open(&args.path)?.parse();

    let laps = laps::find_laps(&samples);
    let windows = windows::find_windows(&samples, &laps, &config);

    let report = match &args.callouts {
        Some(path) => {
            let callouts = score::load_callouts(path)?;
            Some(score::score(&samples, &laps, &windows, &callouts)?)
        }
        None => None,
    };

    let results = baselines::run(&samples, &laps, &windows)?;

    file::save(&args.path, &samples, &laps, &windows, &report, &results)?;

    Ok(())
}
