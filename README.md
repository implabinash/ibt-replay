# ibt-replay

Replays an iRacing `.ibt` telemetry file over WebSocket at the speed it was recorded.
The parser is written from scratch in Rust.

> **Status:** timing and sequence work at 4.0x. Frames currently carry only `speed` and `brake`; all channels are not sent yet.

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
├── consts.rs          defaults
└── bin/ibt-probe.rs   timing client
```

## Results

Speed 4.0, localhost, 53,906 frames, 224.63 s. Machine and OS: `<fill in>`.

| Run               | p50             | p95             | p99             | max             | Final drift       |
| ----------------- | --------------- | --------------- | --------------- | --------------- | ----------------- |
| 1 client          | 0.30 ms         | 0.80 ms         | 0.96 ms         | 6.45 ms         | 0.82 ms           |
| 4 clients (range) | 0.32 to 1.07 ms | 0.87 to 1.77 ms | 1.04 to 1.94 ms | 4.99 to 5.83 ms | -1.52 to -0.42 ms |

## License

MIT, see [LICENSE](LICENSE).
