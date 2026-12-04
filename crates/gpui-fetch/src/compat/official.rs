use gpui::{App, AsyncApp, Component, RenderOnce};

/// The element a [`RenderOnce`] value becomes in the official `gpui` crate.
pub type StageElement<V> = Component<V>;

/// Wraps a [`RenderOnce`] value in the official `gpui` crate's element type.
pub fn stage_element<V: RenderOnce>(view: V) -> StageElement<V> {
    Component::new(view)
}

/// Runs `f` with the app, or returns `None` once the app has been released.
pub fn update<R>(cx: &AsyncApp, f: impl FnOnce(&mut App) -> R) -> Option<R> {
    cx.update(f).ok()
}
