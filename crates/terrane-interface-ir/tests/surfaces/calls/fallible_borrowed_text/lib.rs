pub fn choose_reason(code: i64, reason: &str) -> std::io::Result<Option<&str>> {
    match code {
        200 => Ok(Some(reason)),
        299 => Ok(None),
        _ => Err(std::io::Error::other("not a response code")),
    }
}
