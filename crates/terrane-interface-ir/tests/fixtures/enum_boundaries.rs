pub struct NativeText(Vec<u8>);

impl From<String> for NativeText {
    fn from(text: String) -> Self {
        Self(text.into_bytes())
    }
}

impl AsRef<[u8]> for NativeText {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

#[repr(u8)]
pub enum Message {
    /// A stable unit case, not an integer exposed to the caller.
    Stop = 7,
    Text(NativeText),
    Delay(Option<String>),
}

impl Message {
    pub fn stop() -> Self {
        Self::Stop
    }
}

pub enum Record<Z, A> {
    Fields { first: Z, second: A },
}
