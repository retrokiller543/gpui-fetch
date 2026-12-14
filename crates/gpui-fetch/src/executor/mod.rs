use std::future::{Future, pending};

use gpui::{App, AsyncApp, Task};

use crate::compat;

#[cfg(feature = "tokio")]
pub(crate) mod tokio;

/// Runs the `Send` fetch future of a query; chosen with `#[query(executor = Path)]`.
///
/// Implement it to run fetches somewhere other than GPUI's thread pool, such as an async
/// runtime the fetch needs. Dropping the returned task should cancel the work.
pub trait Executor {
    /// Spawns `future` and returns a GPUI task resolving to its output.
    fn spawn<F>(cx: &App, future: F) -> Task<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static;

    /// Spawns `future` from an async context, such as the body of a query that takes
    /// `cx: &mut AsyncApp`.
    ///
    /// Such a query runs on the main thread, so it can use `cx` before and after the work it
    /// hands off here:
    ///
    /// ```ignore
    /// #[query]
    /// async fn item(cx: &mut AsyncApp, id: u64) -> reqwest::Result<Item> {
    ///     let api = cx.try_read_global(|api: &Api, _| api.clone()).expect("Api is set");
    ///
    ///     Tokio::spawn_from(cx, async move { api.item(id).await }).await
    /// }
    /// ```
    ///
    /// With the official `gpui` crate, if the app has been released the returned task never
    /// resolves, which only happens while the app shuts down and drops its tasks. `gpui-pre`
    /// panics in that case instead.
    fn spawn_from<F>(cx: &AsyncApp, future: F) -> Task<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        let fallback = cx.background_executor().clone();

        match compat::update(cx, |cx| Self::spawn(cx, future)) {
            Some(task) => task,
            None => fallback.spawn(pending()),
        }
    }
}

/// Runs fetches on GPUI's background thread pool; the default executor of `#[query]`.
///
/// It drives plain futures only: a fetch that needs a Tokio reactor (`reqwest`, `tokio::time`)
/// must use [`Tokio`](crate::Tokio) instead.
#[derive(Clone, Copy, Debug, Default)]
pub struct Background;

impl Executor for Background {
    fn spawn<F>(cx: &App, future: F) -> Task<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        cx.background_executor().spawn(future)
    }
}
