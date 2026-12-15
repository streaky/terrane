use std::cell::Cell;
use std::error::Error;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Builder<E> {
    executor: E,
    reject_construction: bool,
}
pub struct Executor(i64);
pub struct Socket(i64);

pub fn builder(offset: i64) -> Builder<Executor> {
    Builder {
        executor: Executor(offset),
        reject_construction: false,
    }
}

pub fn panicking_builder() -> Builder<Executor> {
    Builder {
        executor: Executor(0),
        reject_construction: true,
    }
}

pub fn socket(number: i64) -> Socket {
    Socket(number)
}

impl From<Socket> for i64 {
    fn from(socket: Socket) -> Self {
        socket.0
    }
}

impl From<&Socket> for i64 {
    fn from(socket: &Socket) -> Self {
        socket.0
    }
}

pub trait Dispatch {
    fn offset(&self) -> i64;
}

impl Dispatch for Executor {
    fn offset(&self) -> i64 {
        self.0
    }
}

pub struct Response<B>(B);

pub trait Service {
    type Response;

    fn respond(self) -> Self::Response;
}

pub struct NumberService(i64);
pub struct FlagService(bool);
pub struct ScalarService;
pub struct TextService;

pub fn number_service(number: i64) -> NumberService {
    NumberService(number)
}

pub fn flag_service(flag: bool) -> FlagService {
    FlagService(flag)
}

pub fn scalar_service() -> ScalarService {
    ScalarService
}

pub fn text_service() -> TextService {
    TextService
}

impl Service for NumberService {
    type Response = Response<i64>;

    fn respond(self) -> Self::Response {
        Response(self.0)
    }
}

impl Service for FlagService {
    type Response = Response<bool>;

    fn respond(self) -> Self::Response {
        Response(self.0)
    }
}

impl Service for ScalarService {
    type Response = i64;

    fn respond(self) -> Self::Response {
        5
    }
}

impl Service for TextService {
    type Response = Response<String>;

    fn respond(self) -> Self::Response {
        Response(String::from("not a body"))
    }
}

pub trait Body {
    fn number(self) -> i64;
}

impl Body for i64 {
    fn number(self) -> i64 {
        self
    }
}

impl Body for bool {
    fn number(self) -> i64 {
        i64::from(self)
    }
}

pub struct Drive<'a, I, S, E> {
    builder: &'a Builder<E>,
    inputs: Cell<Option<(I, S)>>,
    yielded: Cell<bool>,
    buffer: [u8; 16 * 1024],
}

impl<E> Builder<E> {
    // B appears only under a nested associated-type equality, not as a
    // method operand or a generic argument of the returned native carrier.
    pub fn drive<'a, I, S, B>(&'a self, io: I, service: S) -> Drive<'a, I, S, E>
    where
        S: Service<Response = Response<B>>,
    {
        if self.reject_construction {
            std::panic::resume_unwind(Box::new("borrowed construction panicked"));
        }
        Drive {
            builder: self,
            inputs: Cell::new(Some((io, service))),
            yielded: Cell::new(false),
            buffer: [0; 16 * 1024],
        }
    }
}

impl<I, S, E, B> Future for Drive<'_, I, S, E>
where
    I: Into<i64>,
    S: Service<Response = Response<B>>,
    E: Dispatch,
    B: Body,
{
    type Output = Result<i64, Box<dyn Error + Send + Sync>>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        std::hint::black_box(&self.buffer);
        if !self.yielded.replace(true) {
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        let (io, service) = self.inputs.take().expect("polled after completion");
        let number = io.into();
        if number < 0 {
            return Poll::Ready(Err(io::Error::other("borrowed completion failed").into()));
        }
        Poll::Ready(Ok(
            self.builder.executor.offset() + number + service.respond().0.number()
        ))
    }
}

pub struct NotDisplay;

pub struct UnprintableDrive<'a, E, I> {
    builder: &'a Builder<E>,
    io: Cell<Option<I>>,
}

impl<E> Builder<E> {
    pub fn drive_unprintable<I>(&self, io: I) -> UnprintableDrive<'_, E, I> {
        UnprintableDrive {
            builder: self,
            io: Cell::new(Some(io)),
        }
    }
}

impl<E: Dispatch, I: Into<i64>> Future for UnprintableDrive<'_, E, I> {
    type Output = Option<Result<i64, NotDisplay>>;

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Self::Output> {
        let number = self.io.take().expect("polled after completion").into();
        Poll::Ready(Some(if number < 0 {
            Err(NotDisplay)
        } else {
            Ok(self.builder.executor.offset() + number)
        }))
    }
}
