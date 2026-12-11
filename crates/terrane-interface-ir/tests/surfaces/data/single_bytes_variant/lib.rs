#[derive(Clone)]
pub enum Event { Binary(Vec<u8>), Ping }
