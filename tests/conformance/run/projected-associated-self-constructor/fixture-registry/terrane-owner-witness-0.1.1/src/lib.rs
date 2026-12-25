pub struct PlainOwner {
    pub label: String,
}

impl PlainOwner {
    pub fn standard() -> Self {
        Self {
            label: "plain".to_owned(),
        }
    }

    pub fn label(&self) -> String {
        self.label.clone()
    }
}

pub struct DefaultOwner<T = String> {
    pub label: T,
}

impl DefaultOwner<String> {
    pub const CODE: u32 = 40 + 2;

    pub fn standard() -> Self {
        Self {
            label: "default".to_owned(),
        }
    }

    pub fn label(&self) -> String {
        self.label.clone()
    }
}

pub struct Codes;

impl Codes {
    pub const CODE: u32 = 17;
    pub const TEXT: &'static str = "hi";
    pub const PRESENT: Option<&'static str> = Some("there");
    pub const ABSENT: Option<&'static str> = None;
    pub const EMPTY: String = String::new();
    pub const NUMBER: Option<u32> = Some(9);
    pub const FLAG: bool = true;
    pub const RATE: f64 = 1.5;

    pub fn text_len(text: &str) -> usize {
        text.len()
    }
}
