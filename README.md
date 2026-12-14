# gpui-fetch

Cached, deduplicated, auto-disposing async queries for [GPUI](https://www.gpui.rs), and
type-state snapshots that give each loading stage of a view its own `RenderOnce` impl.

```rust
use gpui_fetch::query;

#[query]
async fn user_posts(user_id: u64, page: u32) -> Result<Vec<Post>, ApiError> {
    api::posts(user_id, page).await
}

// Anywhere with `&mut App` (a `Context<V>` derefs to it):
let posts = user_posts(cx, 42, 1); // Entity<QueryState<UserPostsQuery>>
```

- **Deduplicated**: every caller asking for the same arguments shares one `QueryState` entity
  and one fetch.
- **Auto-disposing**: the state, and its cache slot, go away when the last handle is dropped,
  unless the query is `#[query(keep_alive)]`.
- **Stale data kept**: a refetch or a failure keeps the last successful data next to the new
  state, so a view never flashes empty.
- **Typed errors**: `Result<T, E>` sets the query's `Error = E`; nothing assumes `anyhow`
  (`anyhow::Result<T>` works too).
- **Only GPUI required**: fetches run on GPUI's background pool by default. Tokio is opt-in.

## Install

With the official `gpui` crate:

```toml
[dependencies]
gpui-fetch = "0.1"
```

With Zed's `gpui-pre` (what `gpui-kit` uses), and Tokio for `reqwest`-style fetches:

```toml
[dependencies]
gpui-fetch = { version = "0.1", default-features = false, features = ["gpui-pre", "macros", "tokio"] }
```

| Feature | Default | Enables |
| --- | --- | --- |
| `gpui` | yes | Builds against the official [`gpui`](https://crates.io/crates/gpui) crate. |
| `gpui-pre` | | Builds against [`gpui-pre`](https://crates.io/crates/gpui-pre) instead. Exclusive with `gpui`. |
| `macros` | yes | The `#[query]` attribute. |
| `tokio` | | The `Tokio` executor, for fetches that need a Tokio reactor. |
| `test-support` | | GPUI's `test-support`, for `TestAppContext`. |

`gpui` and `gpui-pre` are distinct crates whose types do not mix, so exactly one must be enabled.

## Queries

`#[query]` keeps the function's name and visibility, adds `cx: &mut App` as the first
parameter, and generates a unit struct (`UserPostsQuery`) implementing `Query`:

| Option | Effect |
| --- | --- |
| `executor = Path` | The `Executor` that runs the `Send` fetch future. Default `gpui_fetch::Background`. |
| `local` | Run on GPUI's foreground executor; the future may be `!Send`. |
| `keep_alive` | Keep every key's state for the rest of the app. |
| `name = Ident` | Name the generated struct (default: `UpperCamelCase` + `Query`). |
| `crate = path` | Where gpui-fetch is, when renamed or re-exported. |

Every parameter is part of the cache key, so it must be owned and `Clone + Eq + Hash + 'static`,
except:

- `#[app]` parameters, read from the `App` each time a fetch starts (see below);
- a first parameter `cx: &mut AsyncApp`, which implies `local`.

### App state

A fetch on `Background` or `Tokio` runs off the main thread, where the `App` is out of reach.
Mark a parameter `#[app]` and it is read with `FromApp` in `Query::fetch`, on the main thread,
then moved into the future. Every `Global + Clone` implements `FromApp` by cloning itself:

```rust
#[derive(Clone)]
struct Api(reqwest::Client);

impl Global for Api {}

#[query(executor = gpui_fetch::Tokio)]
async fn item(#[app] api: Api, id: u64) -> reqwest::Result<Item> {
    api.0.get(format!("{BASE}/item/{id}.json")).send().await?.json().await
}

cx.set_global(Api(reqwest::Client::new()));
let item = item(cx, 42); // `api` is not an accessor argument and not part of the key
```

A refetch reads the value again, so a changed global applies on the next fetch. Implement
`FromApp` by hand to derive a value from several globals or entities.

When a fetch needs the app around its off-thread work too (to read state, then write the result
back), take `cx: &mut AsyncApp`. The body then runs on the main thread, and
`Executor::spawn_from` hands the rest to an executor, the same way with either GPUI flavor:

```rust
use gpui_fetch::{Executor, Tokio};

#[query]
async fn item(cx: &mut AsyncApp, id: u64) -> reqwest::Result<Item> {
    let api = cx.try_read_global(|api: &Api, _| api.clone()).expect("Api is set");

    Tokio::spawn_from(cx, async move { api.item(id).await }).await
}
```

Reading a query from a view:

```rust
let state = self.posts.read(cx);

state.value().data();      // Option<&Vec<Post>>: current or stale data
state.value().error();     // Option<&ApiError>
state.value().is_loading();
self.posts.update(cx, |state, cx| state.refetch(cx));
```

For fetches the attribute cannot express, implement `Query` by hand and open it with
`cx.query::<MyQuery>(key)` (`QueryExt`).

### Tokio

GPUI's background pool drives plain futures only. Fetches built on Tokio (`reqwest`,
`tokio::time`) need the `tokio` feature:

```rust
fn main() {
    application().run(|cx| {
        gpui_fetch::Tokio::init(cx); // or Tokio::init_from_handle(cx, handle)
        // ...
    });
}

#[query(executor = gpui_fetch::Tokio)]
async fn item(id: u64) -> reqwest::Result<Item> {
    reqwest::get(format!("{API}/item/{id}.json")).await?.json().await
}
```

Dropping a fetch's GPUI task aborts its Tokio task. A custom runtime only needs an `Executor`
implementation.

## Type-state views

`state.stage()` returns a `Stage<T, E>` snapshot: `Loading<T>`, `Ready<T>` or `Failed<T, E>`.
Make the view generic over its stage, implement `RenderOnce` once per stage, and the compiler
guarantees each stage is handled, while `Ready::data()` cannot fail:

```rust
use gpui_fetch::{Failed, Loading, Ready, render_stage, stage_view};

pub struct PostList<S> {
    state: S,
}

stage_view!(PostList); // IntoElement for every PostList<S> that renders

impl RenderOnce for PostList<Loading<Vec<Post>>> { /* skeleton, or stale() data */ }
impl RenderOnce for PostList<Ready<Vec<Post>>> { /* self.state.data() */ }
impl RenderOnce for PostList<Failed<Vec<Post>, ApiError>> { /* self.state.error() */ }

// In the owning view's render:
render_stage!(self.posts.read(cx).stage(), state => PostList { state })
```

`render_stage!` builds the view once per stage arm and converts it into an `AnyElement`. When
the stages need different builder calls, match on `Stage` directly.

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
