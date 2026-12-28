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

```json
{"type":"hello","tick_rate":60,"speed":1.0,"channels":[{"name":"Speed","unit":"m/s"}]}
{"type":"frame","seq":1234,"t":105.3167,"v":{"speed":61.2,"brake":0.0}}
{"type":"end"}
```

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

### Machine

- CPU: AMD Ryzen 5 7530U (12 threads)
- RAM: 7.46 GiB available to WSL2
- OS: Ubuntu 26.04.1 LTS (x86_64) on Windows Subsystem for Linux 2
- Kernel: 6.18.33.2-microsoft-standard-WSL2

Server and probe ran on the same machine (localhost).

### Speed 1.0, one client

File: `formulavee_okayama.ibt`

| Measure                          | Result                          |
| -------------------------------- | ------------------------------- |
| Frames                           | 110,663                         |
| Total time                       | 1844.37 s                       |
| End message received             | yes                             |
| Missing / duplicated / reordered | 0 / 0 / 0                       |
| Delay: mean                      | 0.425 ms                        |
| Delay: p50                       | 0.361 ms                        |
| Delay: p95                       | 1.020 ms                        |
| Delay: p99                       | 1.364 ms (target: under 2 ms)   |
| Delay: max                       | 5.339 ms                        |
| Final drift                      | 0.437 ms (limit: under 16.7 ms) |

## License

MIT, see [LICENSE](LICENSE).
