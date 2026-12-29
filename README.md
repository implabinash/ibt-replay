# ibt-replay

Replays an iRacing `.ibt` telemetry file over WebSocket at the speed it was recorded.
The parser is written from scratch in Rust.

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

## Test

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

## Architecture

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

## Files

```text
src/
├── main.rs            command line and startup
├── parser.rs          .ibt header, channels and samples
├── message.rs         hello, frame and end JSON
├── ws.rs              WebSocket server and pacing
├── laps.rs            Prints the clean and completed laps
└── bin/ibt-probe.rs   timing client
```

## Results

See [RESULTS.md](RESULTS.md)

## License

MIT, see [LICENSE](LICENSE).
