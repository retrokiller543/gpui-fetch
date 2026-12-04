//! Cached, deduplicated, auto-disposing async queries for [GPUI], plus type-state
//! snapshots that let each loading stage of a view get its own `RenderOnce` impl.
//!
//! ```ignore
//! use gpui_fetch::{query, render_stage, stage_view, Failed, Loading, Ready};
//!
//! #[query]
//! async fn user_posts(user_id: u64, page: u32) -> Result<Vec<Post>, ApiError> {
//!     api::posts(user_id, page).await
//! }
//!
//! // Anywhere with `&mut App` (a `Context<V>` derefs to it):
//! let posts = user_posts(cx, 42, 1); // Entity<QueryState<UserPostsQuery>>
//!
//! // In a render fn, one typed impl per stage:
//! render_stage!(posts.read(cx).stage(), state => PostList::new(state))
//! ```
//!
//! Every call with the same arguments shares one [`QueryState`] entity and one fetch. The
//! entity, and its cache slot, go away when the last handle is dropped, unless the query is
//! `keep_alive`.
//!
//! # GPUI flavor
//!
//! Exactly one of these features selects the GPUI crate the library is built against:
//!
//! * `gpui` (default): the official [`gpui`](https://crates.io/crates/gpui) crate.
//! * `gpui-pre`: Zed's [`gpui-pre`](https://crates.io/crates/gpui-pre) crate, used by `gpui-kit`.
//!   Depend with `default-features = false, features = ["gpui-pre", "macros"]`.
//!
//! Both crates name their library `gpui`, so code inside gpui-fetch is the same for either.
//!
//! # Other features
//!
//! * `macros` (default): the [`query`] attribute.
//! * `tokio`: the [`Tokio`] executor, for fetches that need a Tokio reactor (e.g. `reqwest`).
//! * `test-support`: forwards to GPUI's `test-support`.
//!
//! [GPUI]: https://www.gpui.rs

#[cfg(all(feature = "gpui", feature = "gpui-pre"))]
compile_error!(
    "gpui-fetch: the `gpui` and `gpui-pre` features are mutually exclusive; \
     depend on gpui-fetch with `default-features = false` and enable only the flavor you use"
);

#[cfg(not(any(feature = "gpui", feature = "gpui-pre")))]
compile_error!("gpui-fetch: enable exactly one of the `gpui` or `gpui-pre` features");

mod async_value;
mod compat;
mod executor;
mod query;
mod stage;

pub use async_value::AsyncValue;
#[cfg(feature = "tokio")]
pub use executor::tokio::Tokio;
pub use executor::{Background, Executor};
#[cfg(feature = "macros")]
pub use gpui_fetch_macros::query;
pub use query::{FromApp, Query, QueryExt, QueryState};
pub use stage::{Failed, Loading, Ready, Stage};

/// Items used by the code that `#[query]`, [`stage_view!`] and [`render_stage!`] expand to.
#[doc(hidden)]
pub mod __private {
    pub use crate::compat::{StageElement, stage_element};
    pub use crate::query::QueryResult;
    pub use gpui;
}
