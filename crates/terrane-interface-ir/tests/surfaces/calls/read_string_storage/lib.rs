pub fn same_string(left: &String, right: &String) -> bool {
    std::ptr::eq(left, right)
}
