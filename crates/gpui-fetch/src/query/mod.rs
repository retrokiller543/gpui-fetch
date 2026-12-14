use std::hash::Hash;

use gpui::{App, AppContext, Context, Entity, Task};

use crate::async_value::AsyncValue;
use crate::stage::Stage;

mod cache;
mod from_app;

pub use from_app::FromApp;

/// An async fetch keyed by `Key`, whose result is shared by everyone asking for the same key.
///
/// `#[query]` implements it for a unit struct generated from an `async fn`. Implement it by
/// hand for fetches the attribute cannot express.
pub trait Query: 'static {
    /// Identifies one result; equal keys share one [`QueryState`].
    type Key: Clone + Eq + Hash + 'static;
    /// The fetched value.
    type Output: 'static;
    /// Why a fetch failed.
    type Error: 'static;

    /// Keeps the query's states alive for the rest of the app instead of disposing of them
    /// when their last handle is dropped.
    const KEEP_ALIVE: bool = false;

    /// Starts fetching the value for `key`.
    fn fetch(key: Self::Key, cx: &mut App) -> Task<Result<Self::Output, Self::Error>>;
}

/// The shared state of one query key: its [`AsyncValue`] and the fetch in flight.
pub struct QueryState<Q: Query> {
    key: Q::Key,
    value: AsyncValue<Q::Output, Q::Error>,
    fetch: Option<Task<()>>,
}

/// Opens queries from anything that can reach the [`App`].
pub trait QueryExt {
    /// Returns the state for `key`, starting its first fetch if no one holds it yet.
    fn query<Q: Query>(&mut self, key: Q::Key) -> Entity<QueryState<Q>>;
}

/// Splits a fetch function's `Result`-like return type, including aliases such as
/// `anyhow::Result<T>` whose error type is not spelled out.
#[doc(hidden)]
pub trait QueryResult {
    type Ok;
    type Err;

    fn into_result(self) -> Result<Self::Ok, Self::Err>;
}

impl<Q: Query> QueryState<Q> {
    fn new(key: Q::Key, cx: &mut Context<Self>) -> Self {
        let mut state = Self {
            key,
            value: AsyncValue::default(),
            fetch: None,
        };

        state.refetch(cx);

        state
    }

    /// The key this state was fetched for.
    pub fn key(&self) -> &Q::Key {
        &self.key
    }

    /// The current value, with stale data kept across reloads and failures.
    pub fn value(&self) -> &AsyncValue<Q::Output, Q::Error> {
        &self.value
    }

    /// A typed snapshot of the current value.
    pub fn stage(&self) -> Stage<Q::Output, Q::Error> {
        self.value.stage()
    }

    /// Fetches again, keeping the current data as stale until the fetch settles.
    ///
    /// A fetch already in flight is dropped, which cancels it.
    pub fn refetch(&mut self, cx: &mut Context<Self>) {
        let fetch = Q::fetch(self.key.clone(), cx);

        self.value.reload();
        self.fetch = Some(cx.spawn(async move |this, cx| {
            let result = fetch.await;

            // The state was released while fetching, so no one is left to notify.
            let _ = this.update(cx, |state, cx| {
                state.value.settle(result);
                state.fetch = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
}

impl QueryExt for App {
    fn query<Q: Query>(&mut self, key: Q::Key) -> Entity<QueryState<Q>> {
        if let Some(entity) = cache::lookup::<Q>(self, &key) {
            return entity;
        }

        let entity = self.new(|cx| {
            cache::evict_on_release(cx);

            QueryState::new(key.clone(), cx)
        });

        cache::insert(self, key, &entity);

        entity
    }
}

impl<T, E> QueryResult for Result<T, E> {
    type Ok = T;
    type Err = E;

    fn into_result(self) -> Result<T, E> {
        self
    }
}

#[cfg(test)]
mod tests;
