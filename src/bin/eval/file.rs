use anyhow::{Context, Result};
use serde::Serialize;

use std::fs;
use std::path::{Path, PathBuf};

use ibt_replay::laps::Lap;
use ibt_replay::parser::Sample;

use crate::Window;
use crate::baselines::Baseline;
use crate::plot;
use crate::score::Report;

fn track_name(path: &Path) -> Result<String> {
    let file = path.file_stem().context("not a file")?.to_string_lossy();
    let track = file.split('_').nth(1).unwrap_or(&file);
    Ok(track.to_string())
}

fn create_dir(path: &Path) -> Result<PathBuf> {
    let out = Path::new("results").join(track_name(path)?);
    fs::create_dir_all(out.join("plots"))?;
    fs::create_dir_all(out.join("baselines"))?;
    fs::create_dir_all(out.join("scores"))?;
    Ok(out)
}

#[derive(Serialize)]
struct LapWindows<'a> {
    lap: usize,
    windows: Vec<&'a Window>,
}

fn save_windows(out: &Path, windows: &[Window], laps: &[Lap]) -> Result<()> {
    let per_lap: Vec<LapWindows> = laps
        .iter()
        .map(|lap| LapWindows {
            lap: lap.number,
            windows: windows.iter().filter(|w| w.lap == lap.number).collect(),
        })
        .collect();

    save_to_file(out.join("windows.json"), &per_lap)?;

    Ok(())
}

fn save_plots(out: &Path, samples: &[Sample], laps: &[Lap], windows: &[Window]) -> Result<()> {
    for lap in laps {
        let file = out.join("plots").join(format!("lap_{:02}.svg", lap.number));
        plot::plot_lap(&file, samples, lap, windows)?;
    }

    Ok(())
}

fn save_baselines(out: &Path, results: &[Baseline]) -> Result<()> {
    for b in results {
        let file = out.join("baselines").join(format!("{}.json", b.name));
        save_to_file(file, &b.callouts)?;
    }

    Ok(())
}

fn save_scores(out: &Path, results: &[Baseline]) -> Result<()> {
    for b in results {
        let file = out.join("scores").join(format!("{}.json", b.name));
        save_to_file(file, &b.scores)?;
    }

    Ok(())
}

fn save_to_file<T: Serialize>(path: PathBuf, value: &T) -> Result<()> {
    fs::write(path, serde_json::to_string_pretty(value)?)?;
    Ok(())
}

pub fn save(
    path: &Path,
    samples: &[Sample],
    laps: &[Lap],
    windows: &[Window],
    report: &Option<Report>,
    results: &[Baseline],
) -> Result<()> {
    let out = create_dir(path)?;

    save_windows(&out, windows, laps)?;
    save_plots(&out, samples, laps, windows)?;

    if let Some(report) = report {
        let out = Path::new("tests");
        fs::create_dir_all(out.join("scores"))?;
        let file = format!("{}.json", track_name(path)?);
        fs::write(
            out.join("scores").join(file),
            serde_json::to_string_pretty(&report)?,
        )?;
    }

    save_baselines(&out, results)?;
    save_scores(&out, results)?;

    Ok(())
}
