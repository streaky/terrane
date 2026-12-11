#![recursion_limit = "512"]

macro_rules! lists {
    ($inner:ty;) => { $inner };
    ($inner:ty; _ $($tail:tt)*) => { Vec<lists!($inner; $($tail)*)> };
}

// Twelve rows of ten layers and three more: the artifact's root, namespaces,
// namespace, declarations, and declaration mappings bring this to 128.
macro_rules! at_limit {
    ($inner:ty) => {
        lists!($inner;
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _
        )
    };
}

pub fn at_limit() -> at_limit!(bool) { Vec::new() }
pub fn beyond_limit() -> at_limit!(Vec<bool>) { Vec::new() }
pub fn sibling() -> bool { true }

pub struct Unavailable<T = bool>(T);
pub struct Retained(bool);
pub struct TooDeep(bool);

pub trait Marker {
    fn marked(&self) -> bool;
}

impl Marker for Retained {
    fn marked(&self) -> bool { self.0 }
}

impl Marker for TooDeep {
    fn marked(&self) -> bool { self.0 }
}

impl Retained {
    pub fn shallow(&self) -> bool { self.0 }
    pub fn unavailable(&self) -> at_limit!(Vec<Unavailable<bool>>) { Vec::new() }
}

impl TooDeep {
    pub fn deep(&self) -> at_limit!(Vec<bool>) { Vec::new() }
}

pub fn uses_too_deep(value: &TooDeep) -> bool { value.0 }
