use std::fmt;

use super::parser::Sample;

const MAX_STEP: f64 = 0.01;

pub struct Lap {
    pub number: usize,
    pub start: f64,
    pub end: f64,
    pub complete: bool,
    pub clean: bool,
}

impl Lap {
    pub fn duration(&self) -> f64 {
        self.end - self.start
    }
}

impl fmt::Display for Lap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match (self.complete, self.clean) {
            (false, _) => "not complete",
            (true, true) => "complete, clean",
            (true, false) => "complete, pit road",
        };
        write!(f, "lap {:2}: {:.2}s, {kind}", self.number, self.duration())
    }
}

fn step(before: &Sample, after: &Sample) -> f64 {
    let moved = after.channels["LapDistPct"] - before.channels["LapDistPct"];

    if moved < -0.5 {
        moved + 1.0
    } else if moved > 0.5 {
        moved - 1.0
    } else {
        moved
    }
}

pub fn is_reset(before: &Sample, after: &Sample) -> bool {
    step(before, after).abs() > MAX_STEP
}

pub fn find_laps(samples: &[Sample]) -> Vec<Lap> {
    let (Some(first), Some(last)) = (samples.first(), samples.last()) else {
        return Vec::new();
    };

    let mut laps = Vec::new();
    let mut start = first.t;
    let mut had_reset = false;
    let mut on_pit = false;

    for pair in samples.windows(2) {
        let (before, after) = (&pair[0], &pair[1]);
        let a = before.channels["LapDistPct"];
        let b = after.channels["LapDistPct"];

        if is_reset(before, after) {
            had_reset = true;
        } else if a > 0.9 && b < 0.1 {
            let now = before.t + (after.t - before.t) * (1.0 - a) / step(before, after);

            let number = laps.len();
            let complete = number > 0 && !had_reset;
            let clean = complete && !on_pit;
            laps.push(Lap {
                number,
                start,
                end: now,
                complete,
                clean,
            });

            start = now;
            had_reset = false;
            on_pit = false;
        }

        if after.channels["OnPitRoad"] == 1.0 {
            on_pit = true;
        }
    }

    let number = laps.len();
    laps.push(Lap {
        number,
        start,
        end: last.t,
        complete: false,
        clean: false,
    });
    laps
}
