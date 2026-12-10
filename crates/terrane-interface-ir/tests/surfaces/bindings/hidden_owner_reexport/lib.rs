mod generated {
    pub struct GeneratedValue(i64);
    impl GeneratedValue {
        pub fn standard() -> Self { Self(42) }
        pub fn value(&self) -> i64 { self.0 }
    }
}
pub use generated::GeneratedValue;
