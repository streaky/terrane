#[derive(Clone, Copy)]
pub struct StatusCode(u16);

impl StatusCode {
    pub const OK: Self = Self(200);

    pub fn is_success(&self) -> bool { (200..300).contains(&self.0) }
}

pub type HeaderMap = std::collections::BTreeMap<String, String>;
