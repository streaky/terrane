pub fn same_generic<T: AsRef<str>>(left: &T, right: &T) -> bool {
    let left = left.as_ref();
    let right = right.as_ref();
    std::ptr::eq(left.as_ptr(), right.as_ptr()) && left == right
}
