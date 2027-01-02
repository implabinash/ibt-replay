# ibt-replay

Two tools for iRacing `.ibt` telemetry files, both in Rust:

- **`ibt-replay`** plays a recording over WebSocket at the speed it was recorded.
- **`eval`** checks when spoken messages are well timed, so a voice coach does not talk while the driver is busy.

The `.ibt` parser is written from scratch.

## Run

Needs a recent Rust toolchain (edition 2024) and your own `.ibt` file. Telemetry files are not in this repo because they contain personal information.

```bash
git clone <repo-url> ibt-replay
cd ibt-replay
cargo run --release --bin ibt-replay -- path/to/file.ibt --port 9000 --speed 1.0
```

| Argument        | Default  | Meaning                       |
| --------------- | -------- | ----------------------------- |
| `<file.ibt>`    | required | Recording to replay           |
| `-p`, `--port`  | `9000`   | Port on `127.0.0.1`           |
| `-s`, `--speed` | `1.0`    | `4.0` plays four times faster |

At startup the server also prints the complete laps with their times.

## Messages

One `hello`, then one `frame` per sample, then `end`, then the server closes.
Each message is one line of JSON. `hello` and `frame` are split over lines here for reading, and the values are illustrative.

```json
{"type":"hello","tick_rate":60,"speed":1.0,"channels":[
  {"name":"SessionTime","unit":"s"},
  {"name":"Lap","unit":""},
  {"name":"LapDistPct","unit":"%"},
  {"name":"Speed","unit":"m/s"},
  {"name":"Throttle","unit":"%"},
  {"name":"Brake","unit":"%"},
  {"name":"SteeringWheelAngle","unit":"rad"},
  {"name":"Gear","unit":""},
  {"name":"RPM","unit":"revs/min"},
  {"name":"LatAccel","unit":"m/s^2"},
  {"name":"LongAccel","unit":"m/s^2"},
  {"name":"OnPitRoad","unit":""}
]}
{"type":"frame","seq":1234,"t":105.31666666666666,"v":{
  "Speed":61.20000076293945,
  "Lap":3.0,
  "Brake":0.0,
  "SessionTime":105.31666666666666,
  "Throttle":0.8299999833106995,
  "Gear":4.0,
  "LapDistPct":0.42170000076293945,
  "RPM":6500.5,
  "SteeringWheelAngle":-0.11999999731779099,
  "LatAccel":3.200000047683716,
  "LongAccel":-1.399999976158142,
  "OnPitRoad":0.0
}}
{"type":"end"}
```

- All values in `v` are numbers, so `Gear` appears as `4.0` and `OnPitRoad` as `0.0` or `1.0`.
- Key order inside `v` is not fixed, so read values by name.
- `Throttle`, `Brake` and `LapDistPct` are expected to be fractions from 0 to 1, despite the `%` unit.

## Measure timing

With the server running, in a second terminal:

```bash
cargo run --release --bin ibt-probe -- ws://127.0.0.1:9000
```

The probe reports frame count, missing, duplicated and reordered frames, delay (mean, p50, p95, p99, max) and final drift. Delay is measured relative to the first frame.

Four clients at once:

```bash
cargo build --release
for i in 1 2 3 4; do
  ./target/release/ibt-probe ws://127.0.0.1:9000 > probe$i.txt &
done
wait
tail -n 12 probe*.txt
```

## When to speak eval

Run it from the repository root:

```bash
cargo run --release --bin eval -- path/to/file.ibt
```

To also score your own messages:

```bash
cargo run --release --bin eval -- path/to/file.ibt --callouts tests/callouts/okayama.json
```

| Argument         | Default                    | Meaning                 |
| ---------------- | -------------------------- | ----------------------- |
| `<file.ibt>`     | required                   | Recording to evaluate   |
| `-c`, `--config` | `src/bin/eval/config.toml` | Speak window thresholds |
| `--callouts`     | none                       | Messages to score       |

Callout times are session times inside one recording, so each recording needs its own callouts file.

### Speak windows

A sample is quiet when `Brake` is below `brake_max` and the absolute `LatAccel` is below `lat_max`. A speak window is a quiet run of at least `min_secs`. A reset ends a window.

```toml
brake_max = 0.05   # 0 to 1
lat_max = 3.0      # m/s^2
min_secs = 1.5     # seconds
```

### Callouts

```json
[{ "id": "brake_tip", "t_start": 473.0, "duration_s": 2.0, "about_dist": 0.6 }]
```

`about_dist` is optional. It is the `LapDistPct` position the message is about.

### Metrics

Each message is scored, and then each lap. A message belongs to the lap where it starts.

| Field             | Meaning                                                               |
| ----------------- | --------------------------------------------------------------------- |
| `in_window_share` | Share of spoken time inside a speak window. `1.0` is clean            |
| `spill`           | Seconds spoken outside any window                                     |
| `overlap`         | Seconds in which two messages run at once                             |
| `lead_time`       | Seconds from the end of the message to `about_dist`. Negative is late |
| `worst_lead_time` | Smallest lead time in the lap                                         |
| `talk_load`       | Spoken seconds divided by lap time                                    |

There is no combined score.

### Baselines

Every run also builds three schedules, with three 2 s messages on each complete lap, and scores them with the same scorer.

- **random:** random start times from a fixed seed
- **fixed:** equal spacing through the lap
- **greedy:** the earliest window that fits. Messages that do not fit are listed as `unplaced`

### Output

`<track>` is the second `_`-separated part of the file name, so `formulavee_okayama.ibt` gives `okayama`. Laps are numbered from 0.

```text
results/<track>/
├── windows.json     speak windows for each lap
├── plots/           speed trace per lap with windows shaded
├── baselines/       random.json, fixed.json, greedy.json (the messages)
└── scores/          random.json, fixed.json, greedy.json (their scores)

tests/scores/<track>.json    scores for your --callouts file
```

## Architecture

### Replay

```text
file.ibt -> parser.rs -> message.rs -> ws.rs -> clients
            read bytes   build JSON    send on time
                         once
```

- **Build once, share:** all JSON is made at startup and shared by every client through `Arc`.
- **One task per client:** a slow client waits on its own socket, not on the others.
- **No drift build-up:** each frame is sent at `start + (SessionTime - first SessionTime) / speed`.
- **Limit:** 10 clients. Extra clients are closed with "server full".
- **Trade-off:** all frames are held in memory.

### Eval

```text
file.ibt -> parser.rs -> laps.rs -> windows.rs -> score.rs     -> file.rs
            read bytes   find laps  quiet time    baselines.rs    save results
```

- **One scorer:** your messages and the three baselines go through the same code.
- **Deterministic:** the same input and config give the same output.

## Files

```text
src/
├── main.rs              replay: command line and startup
├── lib.rs               code shared by both tools
├── parser.rs            .ibt header, channels and samples
├── laps.rs              finds laps and resets
├── message.rs           hello, frame and end JSON
├── ws.rs                WebSocket server and pacing
└── bin/
    ├── ibt-probe.rs     timing client
    └── eval/
        ├── main.rs      command line and startup
        ├── config.rs    loads the thresholds
        ├── config.toml  threshold values
        ├── windows.rs   finds speak windows
        ├── score.rs     scores messages
        ├── baselines.rs builds the three schedules
        ├── plot.rs      draws lap plots
        └── file.rs      writes results
tests/
├── callouts/            sample messages for each track
└── scores/              their scores
```

## Results

See [RESULTS.md](RESULTS.md) for replay timing and the baseline comparison.

## License

MIT, see [LICENSE](LICENSE).
