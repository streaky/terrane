pub trait Worker: Send + Sync { fn work(&self) -> bool; }
