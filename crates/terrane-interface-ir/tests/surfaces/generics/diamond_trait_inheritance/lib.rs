pub trait Base { fn base(&self) -> i64 { 10 } }
pub trait Left: Base { fn left(&self) -> i64; }
pub trait Right: Base { fn right(&self) -> i64; }
pub trait Diamond: Left + Right { fn diamond(&self) -> i64; }
pub fn diamond_total<T: Diamond>(value: T) -> i64 {
    value.base() + value.left() + value.right() + value.diamond()
}
