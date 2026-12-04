use gpui::{Component, RenderOnce};

/// The element a [`RenderOnce`] value becomes in the official `gpui` crate.
pub type StageElement<V> = Component<V>;

/// Wraps a [`RenderOnce`] value in the official `gpui` crate's element type.
pub fn stage_element<V: RenderOnce>(view: V) -> StageElement<V> {
    Component::new(view)
}
