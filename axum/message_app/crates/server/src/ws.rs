use axum::{
    extract::{
        ConnectInfo,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
};
use axum_extra::{TypedHeader, headers::UserAgent};
use std::{net::SocketAddr, ops::ControlFlow};

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    user_agent: Option<TypedHeader<UserAgent>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> impl IntoResponse {
    let user_agent = if let Some(TypedHeader(user_agent)) = user_agent {
        user_agent.to_string()
    } else {
        String::from("Unknown Browser")
    };

    println!("{user_agent} at {addr} connected");

    ws.on_upgrade(move |socket| handle_socket(socket, addr))
}

//actual ws statemachine. 1 is spawned per connection
async fn handle_socket(mut socket: WebSocket, who: SocketAddr) {
    while let Some(msg) = socket.recv().await {
        let msg = if let Ok(msg) = msg {
            msg
        } else {
            //client disconnected
            return;
        };

        //only echo text and binary cos rest of em get auto replies from
        //tungstenite
        if process_message(&msg).is_break() {
            continue;
        }

        if socket.send(msg).await.is_err() {
            //client disconnected
            return;
        }

        println!("msg sent to {who}");
    }
}

fn process_message(msg: &Message) -> ControlFlow<(), ()> {
    //dont reply for ping, pong and close. cos tungstenite automatically does that
    match msg {
        Message::Text(_) => ControlFlow::Continue(()),
        Message::Binary(_) => ControlFlow::Continue(()),
        _ => ControlFlow::Break(()),
    }
}
