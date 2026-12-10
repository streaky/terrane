pub struct Entry(i64);
pub struct Request(Entry);
pub struct View<'view>(&'view Entry);

impl Request {
    pub fn entry(&self) -> &Entry { &self.0 }
}

pub fn make_view(entry: &Entry) -> View<'_> { View(entry) }

pub fn render<F>(request: &Request, view: F) -> i64
where
    F: for<'view> Fn(&'view Request) -> View<'view>,
{
    view(request).0.0
}
