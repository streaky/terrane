pub fn same_bytes(left: &Vec<u8>, right: &Vec<u8>) -> bool {
    std::ptr::eq(left.as_ptr(), right.as_ptr()) && left == right
}
