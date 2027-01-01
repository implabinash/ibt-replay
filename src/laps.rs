use super::parser::Sample;

pub fn print_laps(samples: &[Sample]) {
    let mut start = None;
    let mut clean = true;

    for pair in samples.windows(2) {
        let (before, after) = (&pair[0], &pair[1]);
        let a = before.channels["LapDistPct"];
        let b = after.channels["LapDistPct"];

        let crossed = a > 0.9 && b < 0.1;
        let step = if crossed { b + 1.0 - a } else { b - a };

        if step.abs() > 0.01 {
            start = None;
        } else if crossed {
            let now = before.t + (after.t - before.t) * (1.0 - a) / step;

            if let Some(start) = start {
                let kind = if clean { "clean" } else { "pit road" };
                println!("{:.2} s  {kind}", now - start);
            }

            start = Some(now);
            clean = true;
        }

        if after.channels["OnPitRoad"] == 1.0 {
            clean = false;
        }
    }
}
