pub trait Sample { fn sample() -> Self; }
pub fn sample_value<T: Sample>() -> T { T::sample() }
