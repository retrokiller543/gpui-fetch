use gpui::{App, AsyncApp, RenderOnce, ViewElement};

/// The element a [`RenderOnce`] value becomes in the `gpui-pre` crate.
pub type StageElement<V> = ViewElement<V>;

/// Wraps a [`RenderOnce`] value in the `gpui-pre` crate's element type.
#[track_caller]
pub fn stage_element<V: RenderOnce>(view: V) -> StageElement<V> {
    ViewElement::new(view)
}

/// Runs `f` with the app; always `Some`, because `gpui-pre`'s `AsyncApp::update` panics
/// instead of failing when the app has been released.
pub fn update<R>(cx: &AsyncApp, f: impl FnOnce(&mut App) -> R) -> Option<R> {
    Some(cx.update(f))
}
