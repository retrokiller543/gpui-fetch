use std::future::{Future, pending};
use std::panic::resume_unwind;

use gpui::{App, Global, Task};
use tokio::runtime::{Builder, Handle, Runtime};
use tokio::task::AbortHandle;

use super::Executor;

const DEFAULT_WORKER_THREADS: usize = 2;

/// Runs fetches on a Tokio runtime, for futures that need its reactor (`reqwest`, `tokio::time`).
///
/// Call [`Tokio::init`] (or [`Tokio::init_from_handle`]) once at startup, then select it with
/// `#[query(executor = gpui_fetch::Tokio)]`. Dropping the GPUI task aborts the Tokio task.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tokio;

/// The Tokio runtime handle, plus the runtime itself when gpui-fetch created it.
struct GlobalTokio {
    owned: Option<Runtime>,
    handle: Handle,
}

/// Aborts the wrapped Tokio task when dropped, so cancelling the GPUI task cancels it too.
struct AbortOnDrop(AbortHandle);

impl Tokio {
    /// Creates a multi-threaded Tokio runtime with two workers, owned by the app.
    ///
    /// # Panics
    ///
    /// Panics if the runtime cannot be created.
    pub fn init(cx: &mut App) {
        let runtime = Builder::new_multi_thread()
            .worker_threads(DEFAULT_WORKER_THREADS)
            .enable_all()
            .build()
            .expect("gpui-fetch could not create its Tokio runtime");
        let handle = runtime.handle().clone();

        cx.set_global(GlobalTokio {
            owned: Some(runtime),
            handle,
        });
    }

    /// Uses a runtime the application owns, for more workers or access outside GPUI.
    pub fn init_from_handle(cx: &mut App, handle: Handle) {
        cx.set_global(GlobalTokio {
            owned: None,
            handle,
        });
    }

    /// Returns the handle of the runtime fetches run on.
    ///
    /// # Panics
    ///
    /// Panics if [`Tokio::init`] or [`Tokio::init_from_handle`] has not been called.
    pub fn handle(cx: &App) -> Handle {
        global(cx).handle.clone()
    }
}

impl Executor for Tokio {
    /// Spawns `future` on Tokio and awaits it from GPUI's background pool.
    ///
    /// A panic in the future resumes in the GPUI task. If Tokio cancels the task on its own,
    /// which happens only while its runtime shuts down, the GPUI task never resolves.
    fn spawn<F>(cx: &App, future: F) -> Task<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        let join = global(cx).handle.spawn(future);
        let abort = AbortOnDrop(join.abort_handle());

        cx.background_executor().spawn(async move {
            let _abort = abort;

            match join.await {
                Ok(output) => output,
                Err(error) if error.is_panic() => resume_unwind(error.into_panic()),
                Err(_) => pending().await,
            }
        })
    }
}

impl Global for GlobalTokio {}

impl Drop for GlobalTokio {
    fn drop(&mut self) {
        if let Some(runtime) = self.owned.take() {
            runtime.shutdown_background();
        }
    }
}

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

fn global(cx: &App) -> &GlobalTokio {
    cx.try_global::<GlobalTokio>()
        .expect("call gpui_fetch::Tokio::init before running a query on Tokio")
}
