use std::marker::PhantomData;

pub struct Label(i64);
pub struct ScopedView<'view, Message, Theme>(i64, PhantomData<(&'view (), Message, Theme)>);
pub type TerminalView<'view, Message = String, Theme = bool> = ScopedView<'view, Message, Theme>;

pub fn label(value: i64) -> Label { Label(value) }

impl<'view, Message, Theme> From<Label> for ScopedView<'view, Message, Theme> {
    fn from(value: Label) -> Self { Self(value.0, PhantomData) }
}

pub trait ViewFn<'view, State, Message, Theme> {
    fn view(&self, state: &'view State) -> TerminalView<'view, Message, Theme>;
}

impl<'view, F, State: 'view, Message, Theme, WidgetValue> ViewFn<'view, State, Message, Theme> for F
where
    F: Fn(&'view State) -> WidgetValue,
    WidgetValue: Into<TerminalView<'view, Message, Theme>>,
{
    fn view(&self, state: &'view State) -> TerminalView<'view, Message, Theme> {
        self(state).into()
    }
}

pub fn render_default<State, Message, Theme>(
    state: &State, view: impl for<'view> ViewFn<'view, State, Message, Theme>,
) -> i64 {
    view.view(state).0
}
