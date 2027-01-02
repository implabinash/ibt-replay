use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use std::{fs, path::Path};

use ibt_replay::laps::{Lap, is_reset};
use ibt_replay::parser::Sample;

use crate::Window;

type Span = (f64, f64);

#[derive(Deserialize, Serialize)]
pub struct Callout {
    pub id: String,
    pub t_start: f64,
    pub duration_s: f64,
    pub about_dist: Option<f64>,
}

impl Callout {
    fn span(&self) -> Span {
        (self.t_start, self.t_start + self.duration_s)
    }
}

#[derive(Serialize)]
pub struct CalloutScore {
    pub id: String,
    pub lap: usize,
    pub in_window_share: f64,
    pub spill: f64,
    pub overlap: f64,
    pub lead_time: Option<f64>,
}

#[derive(Serialize)]
pub struct LapScore {
    pub lap: usize,
    pub callouts: usize,
    pub in_window_share: f64,
    pub spill: f64,
    pub overlap: f64,
    pub worst_lead_time: Option<f64>,
    pub talk_load: f64,
}

#[derive(Serialize)]
pub struct Report {
    callout_scores: Vec<CalloutScore>,
    lap_scores: Vec<LapScore>,
}

pub fn load_callouts(path: &Path) -> Result<Vec<Callout>> {
    let mut callouts: Vec<Callout> = serde_json::from_str(&fs::read_to_string(path)?)?;

    for c in &callouts {
        ensure!(c.duration_s > 0.0, "{}: duration_s must be above 0", c.id);
    }

    callouts.sort_by(|a, b| a.t_start.total_cmp(&b.t_start));
    Ok(callouts)
}

fn shared(a: Span, b: Span) -> Option<Span> {
    let start = a.0.max(b.0);
    let end = a.1.min(b.1);

    if start < end {
        return Some((start, end));
    }

    None
}

fn covered_secs(mut spans: Vec<Span>) -> f64 {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut total = 0.0;
    let mut counted_until = f64::NEG_INFINITY;

    for (start, end) in spans {
        total += (end - start.max(counted_until)).max(0.0);
        counted_until = counted_until.max(end);
    }

    total
}

fn lap_of<'a>(callout: &Callout, laps: &'a [Lap]) -> Result<&'a Lap> {
    let last_lap_end = laps.last().context("no laps")?.end;

    laps.iter()
        .rfind(|lap| lap.start <= callout.t_start)
        .filter(|_| callout.t_start <= last_lap_end)
        .with_context(|| format!("{}: t_start is outside the recording", callout.id))
}

fn secs_inside_window(callout: &Callout, windows: &[Window]) -> f64 {
    windows
        .iter()
        .filter_map(|w| shared(callout.span(), (w.t_start, w.t_end)))
        .map(|(start, end)| end - start)
        .sum()
}

fn spill(callout: &Callout, windows: &[Window]) -> f64 {
    (callout.duration_s - secs_inside_window(callout, windows)).max(0.0)
}

fn in_window_share(callout: &Callout, windows: &[Window]) -> f64 {
    1.0 - spill(callout, windows) / callout.duration_s
}

fn overlap_callout(i: usize, callouts: &[Callout]) -> f64 {
    let spans = callouts
        .iter()
        .enumerate()
        .filter(|(j, _)| *j != i)
        .filter_map(|(_, other)| shared(callouts[i].span(), other.span()))
        .collect();

    covered_secs(spans)
}

fn overlap_lap(lap: &Lap, callouts: &[Callout]) -> f64 {
    let mut spans = Vec::new();

    for (i, first) in callouts.iter().enumerate() {
        if first.t_start >= lap.start && first.t_start < lap.end {
            for second in &callouts[i + 1..] {
                spans.extend(shared(first.span(), second.span()));
            }
        }
    }

    covered_secs(spans)
}

fn time_at(dist: f64, lap: &Lap, samples: &[Sample]) -> Option<f64> {
    samples.windows(2).find_map(|pair| {
        let (before, after) = (&pair[0], &pair[1]);

        let a = before.channels["LapDistPct"];
        let b = after.channels["LapDistPct"];

        let in_lap = before.t >= lap.start && after.t <= lap.end;
        let crosses = a < dist && dist <= b;

        (in_lap && crosses && !is_reset(before, after))
            .then_some(before.t + (after.t - before.t) * (dist - a) / (b - a))
    })
}

fn lead_time(callout: &Callout, lap: &Lap, samples: &[Sample]) -> Option<f64> {
    let arrival = time_at(callout.about_dist?, lap, samples)?;
    Some(arrival - callout.span().1)
}

fn talk_load(spoken: f64, lap: &Lap) -> f64 {
    spoken / lap.duration()
}

fn score_lap(
    lap: &Lap,
    samples: &[Sample],
    windows: &[Window],
    callouts: &[Callout],
) -> Option<LapScore> {
    let mine: Vec<&Callout> = callouts
        .iter()
        .filter(|c| c.t_start >= lap.start && c.t_start < lap.end)
        .collect();

    if mine.is_empty() {
        return None;
    }

    let spoken: f64 = mine.iter().map(|c| c.duration_s).sum();
    let spill: f64 = mine.iter().map(|c| spill(c, windows)).sum();
    let worst_lead_time = mine
        .iter()
        .filter_map(|c| lead_time(c, lap, samples))
        .min_by(f64::total_cmp);

    Some(LapScore {
        lap: lap.number,
        callouts: mine.len(),
        in_window_share: 1.0 - spill / spoken,
        spill,
        overlap: overlap_lap(lap, callouts),
        worst_lead_time,
        talk_load: talk_load(spoken, lap),
    })
}

pub fn score(
    samples: &[Sample],
    laps: &[Lap],
    windows: &[Window],
    callouts: &[Callout],
) -> Result<Report> {
    let callout_scores = callouts
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let lap = lap_of(c, laps)?;

            Ok(CalloutScore {
                id: c.id.clone(),
                lap: lap.number,
                in_window_share: in_window_share(c, windows),
                spill: spill(c, windows),
                overlap: overlap_callout(i, callouts),
                lead_time: lead_time(c, lap, samples),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let lap_scores = laps
        .iter()
        .filter_map(|lap| score_lap(lap, samples, windows, callouts))
        .collect();

    Ok(Report {
        callout_scores,
        lap_scores,
    })
}
