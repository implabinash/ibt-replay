use std::path::Path;

use anyhow::Result;
use plotters::prelude::*;

use ibt_replay::laps::Lap;
use ibt_replay::parser::Sample;

use crate::windows::Window;

pub fn plot_lap(path: &Path, samples: &[Sample], lap: &Lap, windows: &[Window]) -> Result<()> {
    let points: Vec<(f64, f64)> = samples
        .iter()
        .filter(|s| s.t >= lap.start && s.t < lap.end)
        .map(|s| (s.t - lap.start, s.channels["Speed"] * 3.6))
        .collect();

    let duration = lap.duration();
    let top = points.iter().map(|p| p.1).fold(0.0, f64::max) + 10.0;

    let root = SVGBackend::new(path, (1200, 400)).into_drawing_area();
    root.fill(&WHITE)?;

    let mut chart = ChartBuilder::on(&root)
        .caption(lap.to_string(), ("sans-serif", 20))
        .margin(10)
        .x_label_area_size(40)
        .y_label_area_size(50)
        .build_cartesian_2d(0.0..duration, 0.0..top)?;

    chart
        .configure_mesh()
        .x_desc("seconds since lap start")
        .y_desc("speed (km/h)")
        .light_line_style(TRANSPARENT)
        .draw()?;

    for window in windows {
        let left = (window.t_start - lap.start).max(0.0);
        let right = (window.t_end - lap.start).min(duration);

        if left < right {
            let shade = Rectangle::new([(left, 0.0), (right, top)], BLUE.mix(0.2).filled());
            chart.draw_series([shade])?;
        }
    }

    chart.draw_series(LineSeries::new(points, &BLACK))?;
    root.present()?;
    Ok(())
}
