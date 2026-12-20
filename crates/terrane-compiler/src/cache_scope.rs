use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Disabled,
    Build,
    EditorTool,
}

thread_local! {
    static SCOPE: Cell<Scope> = const { Cell::new(Scope::Disabled) };
}

/// Enables persistent compilation caches for the current thread for the duration of `action`.
///
/// The previous setting is restored even if `action` unwinds.
pub fn with_compilation_cache<T>(action: impl FnOnce() -> T) -> T {
    with_enabled(true, action)
}

pub(crate) fn enabled() -> bool {
    SCOPE.get() != Scope::Disabled
}

pub(crate) fn editor_tool() -> bool {
    SCOPE.get() == Scope::EditorTool
}

/// Nested tools publish their own generated sources, but inherit the editor's
/// phase-cache ownership even when that nested preparation is a build.
pub(crate) fn with_tool_cache<T>(editor: bool, action: impl FnOnce() -> T) -> T {
    if editor {
        with_scope(Scope::EditorTool, action)
    } else {
        with_compilation_cache(action)
    }
}

pub(crate) fn with_enabled<T>(enabled: bool, action: impl FnOnce() -> T) -> T {
    let scope = if !enabled {
        Scope::Disabled
    } else if editor_tool() {
        Scope::EditorTool
    } else {
        Scope::Build
    };
    with_scope(scope, action)
}

fn with_scope<T>(scope: Scope, action: impl FnOnce() -> T) -> T {
    struct Restore(Scope);
    impl Drop for Restore {
        fn drop(&mut self) {
            SCOPE.set(self.0);
        }
    }
    let _restore = Restore(SCOPE.replace(scope));
    action()
}
