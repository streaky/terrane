pub fn same_sequence(left: &[String], right: &[String]) -> bool {
    std::ptr::eq(left.as_ptr(), right.as_ptr())
}
