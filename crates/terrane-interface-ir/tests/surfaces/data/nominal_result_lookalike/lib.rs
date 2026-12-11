pub enum Either<L, R> { Left(L), Right(R) }
use Either as Result;
pub fn pick(left: bool) -> Result<i64, String> {
    if left { Either::Left(1) } else { Either::Right(String::from("right")) }
}
pub fn describe(value: &Either<i64, String>) -> String {
    match value { Either::Left(value) => format!("left {value}"), Either::Right(value) => format!("right {value}") }
}
