use terrane_foreign_owner_value::Value;
pub trait Doubled { fn doubled(&self) -> i64; }
impl Doubled for Value { fn doubled(&self) -> i64 { self.amount() * 2 } }
