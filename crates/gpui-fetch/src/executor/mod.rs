use std::future::Future;

use gpui::{App, Task};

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
