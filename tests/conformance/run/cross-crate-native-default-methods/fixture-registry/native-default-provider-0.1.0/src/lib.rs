pub trait NativeValue {
    type Owner: From<u8>;

    fn owner_value(&self) -> Self::Owner {
        Self::Owner::from(5)
    }

    fn selected<U: From<u8>>(&self) -> U {
        assert!(std::mem::size_of::<U>() <= 2, "generic selector panic");
        U::from(7)
    }

    fn label(&self) -> &'static str {
        "default"
    }
}

pub type NativeFailure = Box<dyn std::error::Error + Send + Sync>;


pub trait MutableValue {
    fn update(&mut self, amount: u8) -> Result<u8, NativeFailure>;
}

pub struct ReadyValue<T>(T);

impl<Output: Copy> std::future::IntoFuture for ReadyValue<Output> {
    type Output = Output;
    type IntoFuture = std::future::Ready<Output>;

    fn into_future(self) -> Self::IntoFuture {
        std::future::ready(self.0)
    }
}

pub trait Maker<T: Copy> {
    fn ready_value(&self, value: T) -> ReadyValue<T> {
        ReadyValue(value)
    }
}
