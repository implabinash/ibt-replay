use std::{fs, path::Path};

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Callout {
    pub id: String,
    pub t_start: f64,
    pub duration_s: f64,
    pub about_dist: Option<f64>,
}

pub fn load_callouts(path: &Path) -> Result<Vec<Callout>> {
    let mut callouts: Vec<Callout> = serde_json::from_str(&fs::read_to_string(path)?)?;
    callouts.sort_by(|a, b| a.t_start.total_cmp(&b.t_start));
    Ok(callouts)
}
