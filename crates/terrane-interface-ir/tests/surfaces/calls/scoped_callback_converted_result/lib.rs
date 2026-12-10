use std::marker::PhantomData;

pub struct BorrowedLabel<'view>(&'view str);
pub struct ScopedView<'view, Message, Theme>(i64, PhantomData<(&'view (), Message, Theme)>);

pub fn borrowed_label(value: &String) -> BorrowedLabel<'_> { BorrowedLabel(value) }

impl<'view, Message, Theme> From<BorrowedLabel<'view>> for ScopedView<'view, Message, Theme> {
    fn from(value: BorrowedLabel<'view>) -> Self { Self(value.0.len() as i64, PhantomData) }
}

pub trait ExactViewFn<'view, Message, Theme> {
    fn view(&self, state: &'view String) -> ScopedView<'view, Message, Theme>;
}

impl<'view, F, Message, Theme, WidgetValue> ExactViewFn<'view, Message, Theme> for F
where
    F: Fn(&'view String) -> WidgetValue,
    WidgetValue: Into<ScopedView<'view, Message, Theme>>,
{
    fn view(&self, state: &'view String) -> ScopedView<'view, Message, Theme> {
        self(state).into()
    }
}

pub fn render_exact<Message, Theme>(
    state: &String, message: Message, theme: Theme,
    view: impl for<'view> ExactViewFn<'view, Message, Theme>,
) -> i64 {
    let _ = (message, theme);
    view.view(state).0
}
