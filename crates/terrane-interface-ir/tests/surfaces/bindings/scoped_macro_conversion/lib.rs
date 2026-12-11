use std::borrow::Cow;
use std::marker::PhantomData;
pub struct Element<'a, M = ()>(Cow<'a, str>, PhantomData<M>);
pub struct Text<'a>(Cow<'a, str>);
pub struct Group<'a, M>(Vec<Element<'a, M>>);
impl<'a, M> From<Text<'a>> for Element<'a, M> {
    fn from(text: Text<'a>) -> Self { Self(text.0, PhantomData) }
}
impl<'a, M> From<Group<'a, M>> for Element<'a, M> {
    fn from(group: Group<'a, M>) -> Self { group.0.into_iter().next().unwrap() }
}
pub fn text<'a>(value: impl Into<Cow<'a, str>>) -> Text<'a> { Text(value.into()) }
pub fn row<'a, M>(children: impl IntoIterator<Item = Element<'a, M>>) -> Group<'a, M> {
    Group(children.into_iter().collect())
}
pub fn container<'a, M>(child: impl Into<Element<'a, M>>) -> Group<'a, M> { Group(vec![child.into()]) }
#[macro_export]
macro_rules! row { ($($child:expr),+ $(,)?) => { $crate::row(vec![$(::core::convert::Into::into($child)),+]) }; }
pub fn inspect<F>(state: &String, render: F) -> usize
where F: for<'a> Fn(&'a String) -> Element<'a, ()> { render(state).0.len() }
