use anyhow::Result;
use clap::Parser;
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{accept_async, tungstenite::Message};

const MAX_CLIENT: u8 = 10;

#[derive(Parser, Debug)]
#[command(version)]
struct Cli {
    file: String,

    #[arg(short, long)]
    port: u32,

    #[arg(short, long, default_value_t = 0.1)]
    speed: f32,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Cli::parse();

    let addr = format!("127.0.0.1:{}", args.port);
    let listener = TcpListener::bind(&addr).await?;

    println!(
        "listening on ws://{addr} file={:?} speed={:?}",
        args.file, args.speed
    );

    loop {
        let (stream, peer) = listener.accept().await?;
        println!("client connected: {peer}");

        tokio::spawn(async move {
            if let Err(e) = handle_client(stream).await {
                eprintln!("client {peer} error: {e}");
            }

            println!("client disconnected: {peer}");
        });
    }

    Ok(())
}

async fn handle_client(stream: TcpStream) -> Result<()> {
    stream.set_nodelay(true)?;

    let mut ws = accept_async(stream).await?;

    let hello = json!({
        "type": "hello"
    });

    ws.send(Message::Text(hello.to_string().into())).await?;

    while let Some(msg) = ws.next().await {
        if msg?.is_close() {
            break;
        }
    }

    Ok(())
}
