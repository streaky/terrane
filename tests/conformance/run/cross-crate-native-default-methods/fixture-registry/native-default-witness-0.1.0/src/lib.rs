pub use native_default_provider::{MutableValue, NativeValue};

pub fn panic_free() {
    panic!("free function panic");
}

pub fn panic_generic<T>(_value: T) {
    panic!("generic free function panic: {}", std::any::type_name::<T>());
}

pub struct Wrapped<T>(pub T);

impl<Owner: From<u8>> NativeValue for Wrapped<Owner> {
    type Owner = Owner;
}

impl<T> native_default_provider::Maker<bool> for Wrapped<T> {}

impl<T> native_default_provider::ConcreteMaker<native_default_provider::ReadyKey> for Wrapped<T> {}

impl<T> native_default_provider::SizedMaker<T> for Wrapped<T> {}

pub struct Scoped<Stored>(pub Stored);

impl<T> native_default_provider::BoundedMaker<T> for Scoped<T> where T: Copy {}

pub struct Overridden;

impl Overridden {
    pub fn new() -> Self {
        Self
    }
}

impl NativeValue for Overridden {
    type Owner = u8;

    fn owner_value(&self) -> Self::Owner {
        3
    }

    fn label(&self) -> &'static str {
        "override"
    }
}

impl native_default_provider::Maker<bool> for Overridden {}

pub struct Mutator {
    value: u8,
}

impl Mutator {
    pub fn new(value: u8) -> Self {
        Self { value }
    }

    pub fn value(&self) -> u8 {
        self.value
    }
}

impl NativeValue for Mutator {
    type Owner = u8;
}

impl native_default_provider::MutableValue for Mutator {
    fn update(&mut self, amount: u8) -> Result<u8, native_default_provider::NativeFailure> {
        if amount == 0 {
            return Err(std::io::Error::other("zero update rejected").into());
        }
        self.value += amount;
        Ok(self.value)
    }
}
