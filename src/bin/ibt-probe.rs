use std::collections::HashSet;
use std::time::Instant;

use anyhow::{Context, Result};
use futures_util::StreamExt;
use serde_json::Value;
use tokio_tungstenite::{connect_async, tungstenite::Message};

#[tokio::main]
async fn main() -> Result<()> {
    let url = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "ws://127.0.0.1:9000".to_string());

    let (mut ws, _) = connect_async(url.as_str()).await?;

    let mut speed = 1.0;
    let mut first: Option<(Instant, f64)> = None; // arrival and t of first frame
    let mut lates_ms: Vec<f64> = Vec::new();
    let mut seen = HashSet::new();
    let mut duplicated = 0;
    let mut reordered = 0;
    let mut max_seq = 0;
    let mut got_end = false;

    while let Some(msg) = ws.next().await {
        let now = Instant::now(); // note the time before doing any work

        let Message::Text(text) = msg? else { continue };
        let json: Value = serde_json::from_str(&text)?;

        match json["type"].as_str() {
            Some("hello") => {
                speed = json["speed"].as_f64().context("hello has no speed")?;
                println!("speed from server: {speed}");
            }
            Some("frame") => {
                let seq = json["seq"].as_u64().context("frame has no seq")?;
                let t = json["t"].as_f64().context("frame has no t")?;

                if !seen.insert(seq) {
                    duplicated += 1;
                } else if seq < max_seq {
                    reordered += 1;
                }
                max_seq = max_seq.max(seq);

                let (first_now, first_t) = *first.get_or_insert((now, t));
                let expected = (t - first_t) / speed;
                let actual = now.duration_since(first_now).as_secs_f64();
                lates_ms.push((actual - expected) * 1000.0);
            }
            Some("end") => got_end = true,
            _ => {}
        }
    }

    let (first_now, _) = first.context("no frames received")?;
    let total = first_now.elapsed().as_secs_f64();
    let drift = *lates_ms.last().context("no frames received")?;
    let missing = max_seq + 1 - seen.len() as u64;

    // percentiles need the values sorted, ignoring early/late sign
    let mut sorted: Vec<f64> = lates_ms.iter().map(|x| x.abs()).collect();
    sorted.sort_by(f64::total_cmp);
    let mean = sorted.iter().sum::<f64>() / sorted.len() as f64;
    let percentile = |p: f64| sorted[((sorted.len() - 1) as f64 * p).round() as usize];

    println!("frames     : {}", lates_ms.len());
    println!("total time : {total:.2} s");
    println!("got end    : {got_end}");
    println!("missing    : {missing}");
    println!("duplicated : {duplicated}");
    println!("reordered  : {reordered}");
    println!("mean       : {mean:.3} ms");
    println!("p50        : {:.3} ms", percentile(0.50));
    println!("p95        : {:.3} ms", percentile(0.95));
    println!("p99        : {:.3} ms", percentile(0.99));
    println!("max        : {:.3} ms", percentile(1.0));
    println!("drift      : {drift:.3} ms");

    Ok(())
}
