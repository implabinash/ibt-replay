use serde::Serialize;

use crate::config::Config;
use ibt_replay::laps::{Lap, is_reset};
use ibt_replay::parser::Sample;

fn is_quite(s: &Sample, config: &Config) -> bool {
    let is_braking = s.channels["Brake"] < config.brake_max;
    let is_cornering = s.channels["LatAccel"].abs() < config.lat_max;

    is_braking && is_cornering
}

#[derive(Serialize, Debug)]
pub struct Window {
    pub lap: usize,
    pub t_start: f64,
    pub t_end: f64,
    pub dist_start: f64,
    pub dist_end: f64,
}

impl Window {
    fn new(first: &Sample, last: &Sample, laps: &[Lap], config: &Config) -> Option<Self> {
        if last.t - first.t < config.min_secs {
            return None;
        }

        let lap = laps.iter().rfind(|lap| lap.start <= first.t)?;

        Some(Window {
            lap: lap.number,
            t_start: first.t,
            t_end: last.t,
            dist_start: first.channels["LapDistPct"],
            dist_end: last.channels["LapDistPct"],
        })
    }
}

pub fn find_windows(samples: &[Sample], laps: &[Lap], config: &Config) -> Vec<Window> {
    let mut windows = Vec::new();
    let mut start = None;

    for (i, s) in samples.iter().enumerate() {
        let is_quite = is_quite(s, config);
        let reset = i > 0 && is_reset(&samples[i - 1], s);

        if let Some(first) = start {
            if reset {
                windows.extend(Window::new(first, &samples[i - 1], laps, config));
                start = None;
            } else if !is_quite {
                windows.extend(Window::new(first, s, laps, config));
                start = None;
            }
        }

        if is_quite && start.is_none() {
            start = Some(s);
        }
    }

    if let (Some(first), Some(last)) = (start, samples.last()) {
        windows.extend(Window::new(first, last, laps, config));
    }

    windows
}
