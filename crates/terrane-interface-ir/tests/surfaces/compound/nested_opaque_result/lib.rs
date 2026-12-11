pub struct Opaque<T = String> {
    value: T,
}

impl<T> Opaque<T> {
    pub fn from_value(value: T) -> Self {
        Self { value }
    }

    pub fn into_value(self) -> T {
        self.value
    }
}

pub fn make_text() -> Opaque<String> {
    Opaque::from_value(String::from("text"))
}

pub fn make_flag() -> Opaque<bool> {
    Opaque::from_value(true)
}

pub fn make_nested() -> Opaque<Opaque<bool>> {
    Opaque::from_value(make_flag())
}
