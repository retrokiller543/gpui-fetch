use gpui::{App, Global};

/// A value a query reads from the [`App`] each time it starts a fetch, on the main thread,
/// before the fetch future moves to its executor.
///
/// This is how a query that runs off the main thread (on [`Background`](crate::Background) or
/// [`Tokio`](crate::Tokio)) reaches app state: mark the parameter `#[app]` and the value is
/// read in `Query::fetch` and moved into the future. It is not part of the cache key, and a
/// refetch reads it again.
///
/// Every `Global + Clone` implements it by cloning the global, so a cheaply cloneable client or
/// config stored as a global needs no impl of its own.
///
/// ```ignore
/// #[derive(Clone)]
/// struct Api(reqwest::Client);
///
/// impl Global for Api {}
///
/// #[query(executor = gpui_fetch::Tokio)]
/// async fn item(#[app] api: Api, id: u64) -> reqwest::Result<Item> {
///     api.0.get(format!("{BASE}/item/{id}.json")).send().await?.json().await
/// }
/// ```
pub trait FromApp: Sized {
    /// Reads the value from the app.
    fn from_app(cx: &App) -> Self;
}

impl<T: Global + Clone> FromApp for T {
    /// Clones the global.
    ///
    /// # Panics
    ///
    /// Panics if the global has not been set when the query fetches.
    fn from_app(cx: &App) -> Self {
        cx.global::<T>().clone()
    }
}
