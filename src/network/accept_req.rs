use tokio::net::TcpStream;

pub async fn handle_connection(stream: TcpStream, input_tx: mpsc::Sender<PlayerInputEvent>) {
    let ws = tokio_tungstenite::accept_async(stream).await.unwrap();

    let (mut ws_tx, mut ws_rx) = ws.split();

    while let Some(Ok(msg)) = ws_rx.next().await
    {
        // if let Some(event) = parse_input(msg.into_data())
        // {
        //     let _ = input_tx.send(event).await;
        // }
    }
}

fn parse_input() {
    todo!()
}
