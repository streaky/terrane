pub struct Error(String);
impl Error { pub fn new() -> Self { Self(String::from("failure")) } }
impl std::fmt::Display for Error { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.0) } }
