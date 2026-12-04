# gpui-fetch-macros

The `#[query]` attribute of [gpui-fetch](https://crates.io/crates/gpui-fetch).

## Role

Turns an `async fn` into a `gpui_fetch::Query` implementation plus an accessor that opens the
cached, deduplicated query state.

## Usage

Do not depend on this crate directly: use `gpui_fetch::query`, enabled by gpui-fetch's default
`macros` feature. The two crates are released in lockstep.

## Internal role

The generated code refers to gpui-fetch through `::gpui_fetch` (or the path given with
`#[query(crate = path)]`) and reaches GPUI through `gpui_fetch::__private::gpui`, so the user's
crate needs no particular name for its GPUI dependency.

## Feature flags

None. GPUI flavor selection lives in gpui-fetch.

## License

Licensed under either of MIT or Apache-2.0, at your option.
