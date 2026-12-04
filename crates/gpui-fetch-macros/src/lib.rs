//! The `#[query]` attribute of [gpui-fetch](https://crates.io/crates/gpui-fetch).
//!
//! Use it through `gpui_fetch::query`; the generated code refers to `::gpui_fetch`.

use proc_macro::TokenStream;

mod expand;
mod options;
mod signature;

/// Turns an `async fn` into a cached, deduplicated, auto-disposing GPUI query.
///
/// ```ignore
/// #[gpui_fetch::query]
/// async fn user_posts(user_id: u64, page: u32) -> Result<Vec<Post>, ApiError> {
///     api::posts(user_id, page).await
/// }
///
/// let posts = user_posts(cx, 42, 1); // Entity<QueryState<UserPostsQuery>>
/// ```
///
/// The function is replaced by an accessor with the same name and visibility that takes
/// `cx: &mut App` before the original parameters, and a unit struct (`UserPostsQuery`)
/// implementing `gpui_fetch::Query`.
///
/// # Parameters and return type
///
/// * Every parameter becomes part of the cache key, so it must be owned and
///   `Clone + Eq + Hash + 'static` (`String` or `SharedString`, not `&str`).
/// * A parameter marked `#[app]` is not part of the key: its value is read with
///   `gpui_fetch::FromApp` on the main thread each time a fetch starts, then moved into the
///   future. This is how a query on `Background` or `Tokio` reaches app state, such as a client
///   stored as a `Global + Clone`.
/// * A first parameter `cx: &mut AsyncApp` is not part of the key and implies `local`.
/// * A return type whose last path segment is `Result` (`Result<T, E>`, `anyhow::Result<T>`,
///   `io::Result<T>`) sets `Output = T` and `Error = E`. Any other `T` sets `Output = T` and
///   `Error = Infallible`.
///
/// # Options
///
/// * `executor = Path`: the `gpui_fetch::Executor` that runs the `Send` fetch future
///   (default `gpui_fetch::Background`, GPUI's thread pool; `gpui_fetch::Tokio` with the `tokio`
///   feature).
/// * `local`: run on GPUI's foreground executor instead, with no `Send` requirement.
/// * `keep_alive`: keep each key's state for the rest of the app.
/// * `name = Ident`: the generated struct's name (default: the function name in UpperCamelCase
///   plus `Query`).
/// * `crate = path`: where gpui-fetch is, when it is renamed or re-exported.
#[proc_macro_attribute]
pub fn query(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand::query(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[cfg(test)]
mod tests;
