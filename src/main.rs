use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::{
    net::{TcpListener, TcpStream},
    sync::Semaphore,
};
use tokio_tungstenite::{
    accept_async,
    tungstenite::{
        Message,
        protocol::{CloseFrame, frame::coding::CloseCode},
    },
};

const MAX_CLIENT: u8 = 2;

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
    let limit = Arc::new(Semaphore::new(MAX_CLIENT.into()));

    println!(
        "listening on ws://{addr} file={:?} speed={:?}",
        args.file, args.speed
    );

    loop {
        let (stream, peer) = listener.accept().await?;

        match limit.clone().try_acquire_owned() {
            Ok(permit) => {
                println!("client connected: {peer}");

                tokio::spawn(async move {
                    let _permit = permit;

                    if let Err(e) = handle_client(stream).await {
                        eprintln!("client {peer} error: {e}");
                    }

                    println!("client disconnected: {peer}");
                });
            }
            Err(_) => {
                println!("rejected {peer}: server full");
                tokio::spawn(reject_stream(stream));
            }
        }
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

async fn reject_stream(stream: TcpStream) -> Result<()> {
    if let Ok(mut ws) = accept_async(stream).await {
        let _ = ws
            .close(Some(CloseFrame {
                code: CloseCode::Again,
                reason: "server full".into(),
            }))
            .await;
    }

    Ok(())
}
