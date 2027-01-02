use anyhow::Result;
use serde::Serialize;

use ibt_replay::laps::Lap;
use ibt_replay::parser::Sample;

use crate::Window;
use crate::score;
use crate::score::{Callout, Report};

const PER_LAP: usize = 3;
const LENGTH: f64 = 2.0;
const SEED: u64 = 123;

pub struct Baseline {
    pub name: String,
    pub callouts: Vec<Callout>,
    pub scores: Scores,
}

#[derive(Serialize)]
pub struct Scores {
    pub unplaced: Vec<String>,

    #[serde(flatten)]
    pub report: Report,
}

fn callout(name: &str, lap: &Lap, k: usize, t_start: f64) -> Callout {
    Callout {
        id: format!("{name}_lap{}_{}", lap.number, k),
        t_start,
        duration_s: LENGTH,
        about_dist: None,
    }
}

fn next_random(state: &mut u64) -> f64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

fn random_schedule(laps: &[&Lap]) -> Vec<Callout> {
    let mut state = SEED;
    let mut out = Vec::new();

    for lap in laps {
        for k in 0..PER_LAP {
            let room = lap.duration() - LENGTH;
            let t = lap.start + next_random(&mut state) * room;
            out.push(callout("random", lap, k + 1, t))
        }
    }

    out
}

fn fixed_schedule(laps: &[&Lap]) -> Vec<Callout> {
    let mut out = Vec::new();

    for lap in laps {
        let slice = lap.duration() / PER_LAP as f64;

        for k in 0..PER_LAP {
            let t = lap.start + slice * (k as f64 + 0.5);
            out.push(callout("fixed", lap, k + 1, t))
        }
    }

    out
}

fn earliest_fit(lap: &Lap, windows: &[Window], free_from: f64) -> Option<f64> {
    windows.iter().find_map(|w| {
        let start = w.t_start.max(lap.start).max(free_from);
        let fits = start < lap.end && start + LENGTH <= w.t_end;

        fits.then_some(start)
    })
}

fn greedy_schedule(laps: &[&Lap], windows: &[Window]) -> (Vec<Callout>, Vec<String>) {
    let mut out = Vec::new();
    let mut unplaced = Vec::new();

    let mut free_from = f64::NEG_INFINITY;

    for lap in laps {
        for k in 0..PER_LAP {
            match earliest_fit(lap, windows, free_from) {
                Some(t) => {
                    free_from = t + LENGTH;
                    out.push(callout("greedy", lap, k + 1, t));
                }
                None => unplaced.push(format!("greedy_lap{}_{}", lap.number, k + 1)),
            }
        }
    }

    (out, unplaced)
}

fn evaluate(
    name: &str,
    mut callouts: Vec<Callout>,
    unplaced: Vec<String>,
    samples: &[Sample],
    laps: &[Lap],
    windows: &[Window],
) -> Result<Baseline> {
    callouts.sort_by(|a, b| a.t_start.total_cmp(&b.t_start));
    let report = score::score(samples, laps, windows, &callouts)?;

    Ok(Baseline {
        name: name.to_string(),
        callouts,
        scores: Scores { unplaced, report },
    })
}

pub fn run(samples: &[Sample], laps: &[Lap], windows: &[Window]) -> Result<Vec<Baseline>> {
    let full: Vec<&Lap> = laps.iter().filter(|lap| lap.complete).collect();

    let random = random_schedule(&full);
    let fixed = fixed_schedule(&full);
    let (greedy, unplaced) = greedy_schedule(&full, windows);

    Ok(vec![
        evaluate("random", random, Vec::new(), samples, laps, windows)?,
        evaluate("fixed", fixed, Vec::new(), samples, laps, windows)?,
        evaluate("greedy", greedy, unplaced, samples, laps, windows)?,
    ])
}
