use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::future::{Future, IntoFuture, Ready, ready};
use std::io;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};

const CONVERSION_PANIC_NUMBER: u32 = 51;
const COMPLETION_ERROR_NUMBER: u32 = 61;
const POLL_PROBE_NUMBER: u32 = 71;
static POLL_PROBE_POLLED: AtomicBool = AtomicBool::new(false);

pub fn take_upstream_poll() -> bool {
    POLL_PROBE_POLLED.swap(false, Ordering::Relaxed)
}

// Count allocations only on the thread actively polling the regression task,
// so executor startup and incidental work on other threads are excluded.
thread_local! {
    static ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
}

struct CountingAllocator;

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| {
            if let Some(current) = count.get() {
                count.set(Some(current.saturating_add(1)));
            }
        });
        // SAFETY: The caller supplies a layout valid for this allocation.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: All allocations are delegated to System with this layout.
        unsafe { System.dealloc(ptr, layout) }
    }
}

pub fn count_allocations(probe: impl FnOnce() -> bool) -> (bool, usize) {
    ALLOCATIONS.set(Some(0));
    let completed = probe();
    (completed, ALLOCATIONS.take().unwrap())
}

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

pub fn prepare_again<L, M, S>(label: &'static str, listener: L, maker: M) -> Ticket<L, M, S>
where
    M: for<'a> Make<&'a L, Service = S>,
{
    assert!(!label.is_empty());
    prepare(listener, maker)
}

pub struct TicketFuture {
    output: Ready<io::Result<u32>>,
    buffer: [u32; 4096],
}

impl Future for TicketFuture {
    type Output = io::Result<u32>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.buffer[0] == POLL_PROBE_NUMBER {
            POLL_PROBE_POLLED.store(true, Ordering::Relaxed);
        }
        Pin::new(&mut self.output).poll(cx)
    }
}

impl<L, M, S> IntoFuture for Ticket<L, M, S>
where
    M: for<'a> Make<&'a L, Service = S> + Send,
    S: Into<u32>,
{
    type Output = io::Result<u32>;
    type IntoFuture = TicketFuture;

    fn into_future(self) -> Self::IntoFuture {
        if self.number == CONVERSION_PANIC_NUMBER {
            // Exercise the panic payload boundary without invoking the process panic hook.
            std::panic::resume_unwind(Box::new(String::from("factory IntoFuture witness")));
        }
        let output = if self.number == COMPLETION_ERROR_NUMBER {
            Err(io::Error::other("factory completion witness"))
        } else {
            Ok(self.service.into())
        };
        TicketFuture {
            output: ready(output),
            buffer: [self.number; 4096],
        }
    }
}

pub struct Pending<T>(T);

pub fn start<T>(value: T) -> Pending<T> {
    Pending(value)
}

impl<T: Copy> IntoFuture for Pending<T> {
    type Output = T;
    type IntoFuture = Ready<T>;

    fn into_future(self) -> Self::IntoFuture {
        ready(self.0)
    }
}

pub struct PinnedPending<T>(T);

pub fn start_pinned<T>(value: T) -> PinnedPending<T> {
    PinnedPending(value)
}

type BoxedFuture<T> = Pin<Box<dyn Future<Output = io::Result<T>> + Send>>;

impl<T: Copy + Send + 'static> IntoFuture for PinnedPending<T> {
    type Output = io::Result<T>;
    type IntoFuture = BoxedFuture<T>;

    fn into_future(self) -> Self::IntoFuture {
        // Keep the upstream allocation observable even in optimized runs.
        let boxed: Self::IntoFuture = Box::pin(ready(Ok(self.0)));
        std::hint::black_box(boxed)
    }
}

pub struct UnprintableTicket<L, M, S>(Ticket<L, M, S>);

pub fn prepare_unprintable<L, M, S>(listener: L, maker: M) -> UnprintableTicket<L, M, S>
where
    M: for<'a> Make<&'a L, Service = S>,
{
    UnprintableTicket(prepare(listener, maker))
}

impl<L, M, S> UnprintableTicket<L, M, S> {
    pub fn number(&self) -> u32 {
        self.0.number()
    }
}

impl<L, M, S> IntoFuture for UnprintableTicket<L, M, S>
where
    M: for<'a> Make<&'a L, Service = S> + Send,
    S: Into<u32>,
{
    type Output = Result<u32, ()>;
    type IntoFuture = Ready<Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        ready(Err(()))
    }
}
