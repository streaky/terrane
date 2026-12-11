pub trait NativeValue {
    type Owner: From<u8>;

    fn owner_value(&self) -> Self::Owner {
        Self::Owner::from(5)
    }

    fn selected<T: From<u8>>(&self) -> T {
        assert!(std::mem::size_of::<T>() <= 2, "generic selector panic");
        T::from(7)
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

pub struct ReadyKey;
pub struct SpecialReady<T>(std::marker::PhantomData<T>);

impl std::future::IntoFuture for SpecialReady<ReadyKey> {
    type Output = bool;
    type IntoFuture = std::future::Ready<bool>;

    fn into_future(self) -> Self::IntoFuture {
        std::future::ready(true)
    }
}

pub trait ConcreteMaker<T> {
    fn specialized_ready(&self) -> SpecialReady<T> {
        SpecialReady(std::marker::PhantomData)
    }
}

pub struct SizedReady<T: ?Sized>(std::marker::PhantomData<T>);

impl<T> std::future::IntoFuture for SizedReady<T> {
    type Output = u8;
    type IntoFuture = std::future::Ready<u8>;

    fn into_future(self) -> Self::IntoFuture {
        std::future::ready(23)
    }
}

pub trait SizedMaker<T: ?Sized> {
    fn sized_ready(&self) -> SizedReady<T> {
        SizedReady(std::marker::PhantomData)
    }
}

pub struct BoundedReady<T: ?Sized, U>(std::marker::PhantomData<T>, U);

impl<T: Copy, U: Copy> std::future::IntoFuture for BoundedReady<T, U> {
    type Output = U;
    type IntoFuture = std::future::Ready<U>;

    fn into_future(self) -> Self::IntoFuture {
        std::future::ready(self.1)
    }
}

pub trait BoundedMaker<Owner: ?Sized> {
    fn bounded_ready<T: Copy>(&self, input: T) -> BoundedReady<Owner, T> {
        BoundedReady(std::marker::PhantomData, input)
    }
}
