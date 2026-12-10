#[derive(Clone)]
pub enum Event { Optional { value: Option<u32>, label: Option<String> }, Ping }
