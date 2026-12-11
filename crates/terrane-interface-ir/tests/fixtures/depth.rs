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

pub trait ShallowMarker {
    fn marked(&self) -> bool;
}

impl ShallowMarker for Retained {
    fn marked(&self) -> bool { self.0 }
}

impl ShallowMarker for TooDeep {
    fn marked(&self) -> bool { self.0 }
}

pub trait Marker {
    fn deep(&self) -> at_limit!(Vec<bool>);
}

impl Marker for bool {
    fn deep(&self) -> at_limit!(Vec<bool>) { Vec::new() }
}

impl Marker for Retained {
    fn deep(&self) -> at_limit!(Vec<bool>) { Vec::new() }
}

pub unsafe trait Rejected {}
unsafe impl Rejected for bool {}
unsafe impl Rejected for i64 {}

pub trait Dependent<T: Rejected> {}
impl Dependent<bool> for bool {}
impl Dependent<bool> for TooDeep {}
impl Dependent<i64> for TooDeep {}

pub mod first {
    pub unsafe trait Same {}
    unsafe impl Same for super::TooDeep {}
}

pub mod second {
    pub unsafe trait Same {}
    unsafe impl Same for super::TooDeep {}
}

impl Retained {
    pub fn shallow(&self) -> bool { self.0 }
    pub fn unavailable(&self) -> at_limit!(Vec<Unavailable<bool>>) { Vec::new() }
}

impl TooDeep {
    pub fn deep(&self) -> at_limit!(Vec<bool>) { Vec::new() }
}

pub fn uses_too_deep(value: &TooDeep) -> bool { value.0 }
