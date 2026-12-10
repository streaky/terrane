pub fn invoke_text(mut callback: Box<dyn FnMut(&str)>) {
    callback("first");
    callback("second");
}

pub fn invoke_number(mut callback: Box<dyn FnMut(&mut i64)>) -> i64 {
    let mut value = 6;
    callback(&mut value);
    value
}
