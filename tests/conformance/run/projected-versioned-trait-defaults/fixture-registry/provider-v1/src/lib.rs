pub trait Versioned {
    fn value(&self) -> i64 {
        17
    }
}

pub struct Snapshot(pub i64);

pub fn read_snapshot(snapshot: Snapshot) -> i64 {
    snapshot.0
}
