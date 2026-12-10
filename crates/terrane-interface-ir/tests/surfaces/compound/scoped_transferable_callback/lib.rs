pub struct BorrowedLabel<'a> { value: &'a str }
pub trait Application: Send { fn title(&self) -> String; }
pub fn launch<Render>(application: Box<dyn Application>, render: Render) -> i64
where Render: for<'a> Fn(&'a String) -> BorrowedLabel<'a> + Send + Sync + 'static {
    let title = application.title(); render(&title).value.len() as i64
}
