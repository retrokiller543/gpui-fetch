/// Implements `IntoElement` for views generic over a stage, such as `StoryCard<S>`, whose
/// stages each implement `RenderOnce`.
///
/// `#[derive(IntoElement)]` cannot do this: it implements `IntoElement` for every `S`, while
/// only `StoryCard<Loading<T>>`, `StoryCard<Ready<T>>` and `StoryCard<Failed<T, E>>` render.
/// The view must have exactly one type parameter, the stage.
///
/// ```ignore
/// pub struct StoryCard<S> {
///     state: S,
/// }
///
/// gpui_fetch::stage_view!(StoryCard);
///
/// impl RenderOnce for StoryCard<Ready<Item>> { /* ... */ }
/// impl RenderOnce for StoryCard<Loading<Item>> { /* ... */ }
/// impl RenderOnce for StoryCard<Failed<Item, ApiError>> { /* ... */ }
/// ```
#[macro_export]
macro_rules! stage_view {
    ($($view:ident),+ $(,)?) => {
        $(
            impl<S: 'static> $crate::__private::gpui::IntoElement for $view<S>
            where
                Self: $crate::__private::gpui::RenderOnce,
            {
                type Element = $crate::__private::StageElement<Self>;

                fn into_element(self) -> Self::Element {
                    $crate::__private::stage_element(self)
                }
            }
        )+
    };
}

/// Renders a [`Stage`](crate::Stage) by binding its state and building one view per stage.
///
/// The view expression is repeated for each stage with `state` bound to that stage's
/// type-state, and each result is converted into an `AnyElement`.
///
/// ```ignore
/// render_stage!(self.item.read(cx).stage(), state => StoryCard::new(id, state))
/// ```
#[macro_export]
macro_rules! render_stage {
    ($stage:expr, $state:ident => $view:expr $(,)?) => {
        match $stage {
            $crate::Stage::Loading($state) => {
                $crate::__private::gpui::IntoElement::into_any_element($view)
            }
            $crate::Stage::Ready($state) => {
                $crate::__private::gpui::IntoElement::into_any_element($view)
            }
            $crate::Stage::Failed($state) => {
                $crate::__private::gpui::IntoElement::into_any_element($view)
            }
        }
    };
}
