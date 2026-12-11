pub use std::option::Option as Maybe;
pub use std::result::Result as Outcome;
pub use std::char::from_u32 as character;
pub use std::str::from_utf8 as text;
pub use terrane_outcome_alias_witness::Failure;
pub use terrane_outcome_alias_witness::Response;
pub use newer::NewFailure;
pub use old_hidden::OldHiddenFailure;
pub use terrane_transitive_alias_bridge::{
    opaque_transitive, public_transitive, bridge_reader, TransitiveReader as BridgeReader,
    NewFailure as TransitiveFailure,
};

pub enum Either<L, R> {
    Left(L),
    Right(R),
}

pub use self::Either as Result;

pub fn pick(left: bool) -> Result<i64, String> {
    if left {
        Either::Left(1)
    } else {
        Either::Right("right".to_owned())
    }
}

pub fn describe(value: &Either<i64, String>) -> String {
    match value {
        Either::Left(value) => format!("left {value}"),
        Either::Right(value) => format!("right {value}"),
    }
}

pub fn parse(input: &str) -> Outcome<i64, std::io::Error> {
    input.parse().map_err(std::io::Error::other)
}

pub fn maybe(present: bool) -> Maybe<i64> {
    present.then_some(41)
}

pub fn external(ok: bool) -> terrane_outcome_alias_witness::Result<i64> {
    if ok { Ok(2) } else { Err(Failure) }
}

pub fn renamed(ok: bool) -> terrane_outcome_alias_witness::Verdict<i64> {
    external(ok)
}

pub fn external_maybe(present: bool) -> terrane_outcome_alias_witness::Maybe<i64> {
    present.then_some(3)
}

pub fn nested(present: bool, ok: bool) -> Option<terrane_outcome_alias_witness::Result<i64>> {
    present.then(|| external(ok))
}

pub struct Reader;

impl Reader {
    pub fn open(ok: bool) -> terrane_outcome_alias_witness::Result<i64> {
        external(ok)
    }

    pub fn read(&self, ok: bool) -> terrane_outcome_alias_witness::Verdict<i64> {
        external(ok)
    }

    pub async fn asynchronous(&self, ok: bool) -> terrane_outcome_alias_witness::Result<i64> {
        external(ok)
    }
}

pub fn reader() -> Reader { Reader }

pub fn opaque(ok: bool) -> terrane_outcome_alias_witness::OpaqueResult<i64> {
    if ok { Ok(4) } else { Err(terrane_outcome_alias_witness::OpaqueFailure) }
}

pub fn duration() -> std::time::Duration {
    std::time::Duration::from_secs(4)
}

pub struct Timer<T>(T, fn(T) -> u64);

impl<T: std::fmt::Debug> std::future::IntoFuture for Timer<T> {
    type Output = u64;
    type IntoFuture = std::future::Ready<u64>;

    fn into_future(self) -> Self::IntoFuture {
        std::future::ready((self.1)(self.0))
    }
}

pub fn timer() -> Timer<std::time::Duration> {
    Timer(std::time::Duration::from_secs(72), |elapsed| elapsed.as_secs())
}

impl terrane_outcome_alias_witness::Index<Reader> for &str {
    fn index(&self, _row: &Reader) -> terrane_outcome_alias_witness::Result<i64> {
        Ok(self.len() as i64)
    }
}

pub fn response() -> terrane_outcome_alias_witness::Response {
    terrane_outcome_alias_witness::Packet { value: 6 }
}

pub fn new_version(ok: bool) -> newer::Result<i64> {
    if ok { Ok(7) } else { Err(NewFailure) }
}

pub fn old_transitive(ok: bool) -> old_hidden::Result<i64> {
    if ok { Ok(10) } else { Err(OldHiddenFailure) }
}

pub mod util {
    pub fn error_value() -> anyhow::Error { anyhow::Error::msg("inferred private failure") }

    pub fn error_text(error: anyhow::Error) -> String { error.to_string() }
}

pub fn public_error_value() -> TransitiveFailure { TransitiveFailure }

pub fn public_error_text(error: TransitiveFailure) -> String { error.to_string() }

pub fn inferred_call(ok: bool) -> anyhow::Result<i64> {
    if ok { Ok(11) } else { Err(anyhow::Error::msg("inferred private failure")) }
}

pub struct InferredClient;

impl InferredClient {
    pub fn call(&self, ok: bool) -> anyhow::Result<i64> {
        inferred_call(ok)
    }

    pub async fn asynchronous(&self, ok: bool) -> anyhow::Result<i64> {
        inferred_call(ok)
    }
}

pub fn inferred_client() -> InferredClient { InferredClient }
