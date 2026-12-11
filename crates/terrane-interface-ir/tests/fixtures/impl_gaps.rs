pub struct Defaulted<T = bool>(T);

pub trait Marker {}

impl Marker for bool {}
impl Marker for Defaulted<bool> {}

pub trait Applied<T> {}

impl Applied<bool> for bool {}
impl Applied<i64> for bool {}
