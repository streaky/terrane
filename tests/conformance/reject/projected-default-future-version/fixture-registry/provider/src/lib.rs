pub struct Gate<T>(std::marker::PhantomData<T>);

impl std::future::IntoFuture for Gate<keys::Key> {
    type Output = bool;
    type IntoFuture = std::future::Ready<bool>;

    fn into_future(self) -> Self::IntoFuture {
        std::future::ready(true)
    }
}

pub trait Maker<T> {
    fn ready(&self) -> Gate<T> {
        Gate(std::marker::PhantomData)
    }
}
