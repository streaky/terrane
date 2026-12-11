pub struct Packet { pub value: i64, pub enabled: bool }
#[macro_export]
macro_rules! disable { ($packet:expr) => {{ let packet = $packet; packet.enabled = false; packet.value }}; }
