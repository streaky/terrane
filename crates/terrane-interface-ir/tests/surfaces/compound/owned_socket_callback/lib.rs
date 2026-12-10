pub struct WebSocket(std::net::TcpStream);
pub struct CloseFrame { pub code: u16, pub reason: String }
pub enum Message { Close(Option<CloseFrame>) }
pub async fn exercise<F, Fut>(socket: WebSocket, handler: F)
where F: Fn(WebSocket) -> Fut + Send, Fut: Future<Output=()> + Send {
    handler(socket).await
}
