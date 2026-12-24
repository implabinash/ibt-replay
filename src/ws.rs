use std::sync::Arc;

use anyhow::Result;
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

use crate::Cli;

const MAX_CLIENT: u8 = 10;

pub async fn config_ws(args: Cli, msg: String) -> Result<()> {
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

                let msg = msg.clone();
                tokio::spawn(async move {
                    let _permit = permit;

                    if let Err(e) = handle_client(stream, msg).await {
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
}

async fn handle_client(stream: TcpStream, msg: String) -> Result<()> {
    stream.set_nodelay(true)?;

    let mut ws = accept_async(stream).await?;

    ws.send(Message::Text(msg.to_string().into())).await?;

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
