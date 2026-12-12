use std::future::{IntoFuture, Ready, ready};
use std::io;
use std::rc::Rc;

const CONVERSION_PANIC_NUMBER: u32 = 51;
const COMPLETION_ERROR_NUMBER: u32 = 61;

pub struct Listener(u32);
pub struct SendMaker(u32);
pub struct LocalMaker(Rc<u16>);
pub struct StaticMaker;

pub fn listener(number: u32) -> Listener {
    Listener(number)
}

pub fn send_maker(number: u32) -> SendMaker {
    SendMaker(number)
}

pub fn local_maker(number: u16) -> LocalMaker {
    LocalMaker(Rc::new(number))
}

pub fn static_maker() -> StaticMaker {
    StaticMaker
}

pub trait Make<Connection> {
    type Service;

    fn make(&self, connection: Connection) -> (u32, Self::Service);
}

impl Make<&Listener> for SendMaker {
    type Service = u32;

    fn make(&self, connection: &Listener) -> (u32, Self::Service) {
        (connection.0, connection.0 + self.0)
    }
}

impl Make<&Listener> for LocalMaker {
    type Service = u16;

    fn make(&self, connection: &Listener) -> (u32, Self::Service) {
        (connection.0 + u32::from(*self.0), *self.0)
    }
}

impl Make<&'static Listener> for StaticMaker {
    type Service = u32;

    fn make(&self, connection: &'static Listener) -> (u32, Self::Service) {
        (connection.0, connection.0)
    }
}

pub struct Ticket<L, M, S> {
    _listener: L,
    _maker: M,
    number: u32,
    service: S,
}

impl<L, M, S> Ticket<L, M, S> {
    pub fn number(&self) -> u32 {
        self.number
    }
}

pub fn prepare<L, M, S>(listener: L, maker: M) -> Ticket<L, M, S>
where
    M: for<'a> Make<&'a L, Service = S>,
{
    let (number, service) = maker.make(&listener);
    Ticket {
        _listener: listener,
        _maker: maker,
        number,
        service,
    }
}

impl<L, M, S> IntoFuture for Ticket<L, M, S>
where
    M: for<'a> Make<&'a L, Service = S> + Send,
    S: Into<u32>,
{
    type Output = io::Result<u32>;
    type IntoFuture = Ready<io::Result<u32>>;

    fn into_future(self) -> Self::IntoFuture {
        if self.number == CONVERSION_PANIC_NUMBER {
            // Exercise the panic payload boundary without invoking the process panic hook.
            std::panic::resume_unwind(Box::new(String::from("factory IntoFuture witness")));
        }
        ready(if self.number == COMPLETION_ERROR_NUMBER {
            Err(io::Error::other("factory completion witness"))
        } else {
            Ok(self.service.into())
        })
    }
}
