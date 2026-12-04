use gpui::{RenderOnce, ViewElement};

/// The element a [`RenderOnce`] value becomes in the `gpui-pre` crate.
pub type StageElement<V> = ViewElement<V>;

/// Wraps a [`RenderOnce`] value in the `gpui-pre` crate's element type.
#[track_caller]
pub fn stage_element<V: RenderOnce>(view: V) -> StageElement<V> {
    ViewElement::new(view)
}
