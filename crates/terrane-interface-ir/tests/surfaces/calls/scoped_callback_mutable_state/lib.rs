pub struct BorrowedLabel<'view>(&'view str);
pub struct MutableState(String);

impl MutableState {
    pub fn new(value: String) -> Self { Self(value) }

    pub fn mark(&mut self) { self.0.push('!'); }
}

pub fn mutable_state_label(state: &MutableState) -> BorrowedLabel<'_> { BorrowedLabel(&state.0) }

pub fn run_application<State, Boot, Update, View, Title>(boot: Boot, update: Update, view: View, title: Title) -> i64
where
    Boot: Fn() -> State + Send + 'static,
    Update: Fn(&mut State, i64) + Send + Sync + 'static,
    View: for<'view> Fn(&'view State) -> BorrowedLabel<'view> + Send + Sync + 'static,
    Title: Fn(&State) -> String + Send + Sync + 'static,
{
    let mut state = boot();
    update(&mut state, 1);
    view(&state).0.len() as i64 + title(&state).len() as i64
}
