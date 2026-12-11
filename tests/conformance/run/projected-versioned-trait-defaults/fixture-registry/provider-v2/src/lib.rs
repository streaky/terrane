pub trait Versioned {
    fn value(&self) -> bool {
        true
    }
}

pub struct Snapshot(pub bool);

pub fn read_snapshot(snapshot: Snapshot) -> bool {
    snapshot.0
}

pub struct Hidden(pub bool);
