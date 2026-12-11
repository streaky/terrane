pub trait Initializer<State> {
    fn initialize(self) -> State;
}

impl<F, State> Initializer<State> for F
where
    F: FnOnce() -> State,
{
    fn initialize(self) -> State {
        self()
    }
}

pub trait Reducer<State, Message> {
    fn reduce(self, state: State, message: Message) -> State;
}

impl<F, State, Message> Reducer<State, Message> for F
where
    F: FnOnce(State, Message) -> State,
{
    fn reduce(self, state: State, message: Message) -> State {
        self(state, message)
    }
}

pub fn run_correlated<State, Message>(
    initializer: impl Initializer<State>,
    message: Message,
    reducer: impl Reducer<State, Message>,
) -> State {
    reducer.reduce(initializer.initialize(), message)
}

pub fn compose<State, Message>(
    initializer: impl Initializer<State>,
    message: impl Initializer<Message>,
    reducer: impl Reducer<State, Message>,
) -> State {
    reducer.reduce(initializer.initialize(), message.initialize())
}
