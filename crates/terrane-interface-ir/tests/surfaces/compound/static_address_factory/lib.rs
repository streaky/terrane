use std::{io, net};
mod sealed { pub trait Address { fn as_text(&self) -> &str; } }
pub trait ToSocketAddrs: sealed::Address {}
impl sealed::Address for String { fn as_text(&self) -> &str { self } }
impl ToSocketAddrs for String {}
pub struct TcpListener(net::TcpListener);
pub struct TcpStream(net::TcpStream);
impl TcpListener { pub async fn bind<A: ToSocketAddrs>(addr: A) -> io::Result<Self> { net::TcpListener::bind(addr.as_text()).map(Self) } }
impl TcpStream { pub async fn connect<A: ToSocketAddrs>(addr: A) -> io::Result<Self> { net::TcpStream::connect(addr.as_text()).map(Self) } }
