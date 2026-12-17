use std::fmt::{Debug, Display};
use std::future::{ready, IntoFuture, Ready};
use std::io;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicU32, Ordering};

static CONSTRUCTIONS: AtomicU32 = AtomicU32::new(0);
static CONVERSIONS: AtomicU32 = AtomicU32::new(0);

pub struct ReadyValue<T>(T);

impl<Output> IntoFuture for ReadyValue<Output> {
    type Output = Output;
    type IntoFuture = Ready<Output>;

    fn into_future(self) -> Self::IntoFuture {
        CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        ready(self.0)
    }
}

pub fn ready_value<T>(value: T) -> ReadyValue<T> {
    CONSTRUCTIONS.fetch_add(1, Ordering::SeqCst);
    ReadyValue(value)
}

pub struct ReadyResult(bool);

impl IntoFuture for ReadyResult {
    type Output = Result<u32, io::Error>;
    type IntoFuture = Ready<Self::Output>;

    fn into_future(self) -> Self::IntoFuture {
        CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        ready(if self.0 {
            Ok(7)
        } else {
            Err(io::Error::other("ready result failed"))
        })
    }
}

pub fn ready_result(succeed: bool) -> ReadyResult {
    CONSTRUCTIONS.fetch_add(1, Ordering::SeqCst);
    ReadyResult(succeed)
}

pub fn construction_count() -> u32 {
    CONSTRUCTIONS.load(Ordering::SeqCst)
}

pub fn conversion_count() -> u32 {
    CONVERSIONS.load(Ordering::SeqCst)
}

pub struct Broken<T>(T);

pub fn broken<T>(value: T, during_construction: bool) -> Broken<T> {
    if during_construction {
        std::panic::resume_unwind(Box::new("constructor failed"));
    }
    Broken(value)
}

pub fn broken_facade() -> Broken<u32> {
    broken(0, false)
}

impl<T> IntoFuture for Broken<T> {
    type Output = T;
    type IntoFuture = Ready<T>;

    fn into_future(self) -> Self::IntoFuture {
        std::panic::resume_unwind(Box::new("conversion failed"))
    }
}

pub async fn broken_poll() -> u32 {
    let mut first = true;
    std::future::poll_fn(|cx| {
        if std::mem::take(&mut first) {
            cx.waker().wake_by_ref();
            std::task::Poll::Pending
        } else {
            std::panic::resume_unwind(Box::new("second poll failed"))
        }
    })
    .await
}

pub struct Specialized<T>(T);

impl IntoFuture for Specialized<u8> {
    type Output = u32;
    type IntoFuture = Ready<u32>;

    fn into_future(self) -> Self::IntoFuture {
        CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        ready(u32::from(self.0))
    }
}

pub fn specialized_byte() -> Specialized<u8> {
    Specialized(17)
}

pub fn specialized_flag() -> Specialized<bool> {
    Specialized(true)
}

pub fn read_specialized(value: Specialized<bool>) -> bool {
    value.0
}

pub struct CopyGate<T>(T);

impl<T: Copy + Display> IntoFuture for CopyGate<T> {
    type Output = T;
    type IntoFuture = Ready<T>;

    fn into_future(self) -> Self::IntoFuture {
        CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        ready(self.0)
    }
}

pub fn copy_gate_number() -> CopyGate<i64> {
    CopyGate(19)
}

pub fn copy_gate_text() -> CopyGate<String> {
    CopyGate(String::from("not-copy"))
}

pub fn read_copy_gate(value: CopyGate<String>) -> String {
    value.0
}

pub struct ScopedValue<'a>(u32, PhantomData<&'a ()>);

impl<'a: 'static> IntoFuture for ScopedValue<'a> {
    type Output = u32;
    type IntoFuture = Ready<u32>;

    fn into_future(self) -> Self::IntoFuture {
        CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        ready(self.0)
    }
}

pub fn scoped_value() -> ScopedValue<'static> {
    ScopedValue(21, PhantomData)
}

pub struct UnsizedText(pub str);

pub struct Key<T>(pub (T,));

pub struct SizedGate<T: ?Sized>(u32, PhantomData<T>);

impl<T> IntoFuture for SizedGate<T> {
    type Output = u32;
    type IntoFuture = Ready<u32>;

    fn into_future(self) -> Self::IntoFuture {
        CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        ready(self.0)
    }
}

pub fn sized_gate_byte() -> SizedGate<u8> {
    SizedGate(23, PhantomData)
}

pub fn sized_gate_key() -> SizedGate<Key<u8>> {
    SizedGate(27, PhantomData)
}

pub fn sized_gate_text() -> SizedGate<UnsizedText> {
    SizedGate(29, PhantomData)
}

pub fn read_sized_gate(value: SizedGate<UnsizedText>) -> u32 {
    value.0
}

pub struct RelaxedGate<T: ?Sized>(u32, PhantomData<T>);

impl<T: ?Sized> IntoFuture for RelaxedGate<T> {
    type Output = u32;
    type IntoFuture = Ready<u32>;

    fn into_future(self) -> Self::IntoFuture {
        CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        ready(self.0)
    }
}

pub fn relaxed_gate_str() -> RelaxedGate<str> {
    RelaxedGate(31, PhantomData)
}

pub struct ArrayGate<T>(T);

impl IntoFuture for ArrayGate<[u32; 3]> {
    type Output = bool;
    type IntoFuture = Ready<bool>;

    fn into_future(self) -> Self::IntoFuture {
        let [first, _, last] = self.0;
        ready(first == last)
    }
}

impl<T: Debug> IntoFuture for ArrayGate<[T; 2]> {
    type Output = T;
    type IntoFuture = Ready<T>;

    fn into_future(self) -> Self::IntoFuture {
        let [first, _] = self.0;
        ready(first)
    }
}

pub fn array_gate() -> ArrayGate<[u32; 2]> {
    ArrayGate([37, 0])
}

pub fn array_gate_three() -> ArrayGate<[u32; 3]> {
    ArrayGate([37, 0, 38])
}

pub enum ReadyFlag {
    Raised,
    Lowered,
}

impl IntoFuture for ReadyFlag {
    type Output = bool;
    type IntoFuture = Ready<bool>;

    fn into_future(self) -> Self::IntoFuture {
        CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        ready(matches!(self, Self::Raised))
    }
}

pub fn ready_flag() -> ReadyFlag {
    ReadyFlag::Raised
}

pub async fn take_flag_once() -> ReadyFlag {
    ReadyFlag::Lowered
}

pub fn read_flag(value: ReadyFlag) -> u32 {
    match value {
        ReadyFlag::Raised => 37,
        ReadyFlag::Lowered => 41,
    }
}

pub async fn take_value_once() -> ReadyValue<u32> {
    ReadyValue(43)
}

pub fn read_ready_value(value: ReadyValue<u32>) -> u32 {
    value.0
}

pub fn ready_slot() -> ReadyValue<MaybeUninit<u32>> {
    ReadyValue(MaybeUninit::uninit())
}

pub fn byte_slot() -> MaybeUninit<u8> {
    MaybeUninit::uninit()
}

pub fn fill_slots(mut slot: MaybeUninit<u32>, mut byte: MaybeUninit<u8>, value: u32) -> u32 {
    *slot.write(value) + u32::from(*byte.write(5))
}
