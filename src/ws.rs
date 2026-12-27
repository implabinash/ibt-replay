use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use futures_util::{SinkExt, StreamExt};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::Semaphore,
    time::{Instant, sleep_until, timeout},
};
use tokio_tungstenite::{
    accept_async,
    tungstenite::{
        Message,
        protocol::{CloseFrame, frame::coding::CloseCode},
    },
};

use crate::Cli;
use crate::Reply;

const MAX_CLIENT: u8 = 10;

pub async fn config_ws(args: Cli, reply: Reply) -> Result<()> {
    let addr = format!("127.0.0.1:{}", args.port);
    let listener = TcpListener::bind(&addr).await?;
    let limit = Arc::new(Semaphore::new(MAX_CLIENT.into()));
    let reply = Arc::new(reply);

    println!(
        "listening on ws://{addr} file={:?} speed={:?}",
        args.path, args.speed
    );

    loop {
        let (stream, peer) = listener.accept().await?;

        match limit.clone().try_acquire_owned() {
            Ok(permit) => {
                println!("client connected: {peer}");

                let reply = reply.clone();

                tokio::spawn(async move {
                    let _permit = permit;

                    if let Err(e) = handle_client(stream, reply).await {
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

async fn handle_client(stream: TcpStream, reply: Arc<Reply>) -> Result<()> {
    stream.set_nodelay(true)?;
    let mut ws = accept_async(stream).await?;

    ws.send(Message::Text(reply.hello.clone().into())).await?;

    let start = Instant::now();

    for frame in &reply.frames {
        sleep_until(start + frame.due).await;
        ws.send(Message::Text(frame.json.clone().into())).await?;
    }

    ws.send(Message::Text(reply.end.clone().into())).await?;

    ws.close(None).await?;

    let _ = timeout(Duration::from_secs(5), async {
        while let Some(Ok(_)) = ws.next().await {}
    })
    .await;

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
