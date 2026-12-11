pub trait Inspect: Send + Sync {
    fn marker(&self) -> bool;

    fn inspect_text(&self, left: &str, right: &str) -> bool {
        std::ptr::eq(left.as_ptr(), right.as_ptr()) && left == right
    }

    fn inspect_strings(&self, left: &[String], right: &[String]) -> bool {
        std::ptr::eq(left.as_ptr(), right.as_ptr())
    }
}
