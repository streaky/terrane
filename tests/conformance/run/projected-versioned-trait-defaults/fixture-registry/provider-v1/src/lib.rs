pub trait Versioned {
    fn value(&self) -> i64 {
        17
    }
}

pub struct Snapshot(pub i64);

pub fn read_snapshot(snapshot: Snapshot) -> i64 {
    snapshot.0
}

pub struct Hidden(pub i64);

pub fn hidden() -> Hidden {
    Hidden(29)
}
