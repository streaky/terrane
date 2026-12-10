#[allow(drop_bounds)]
pub trait DropAware: Drop {
    fn label(&self) -> String;
}

pub fn consume_drop<T: DropAware + 'static>(value: T) -> String { value.label() }
