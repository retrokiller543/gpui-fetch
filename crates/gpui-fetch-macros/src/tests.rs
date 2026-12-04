use proc_macro2::TokenStream;

use crate::expand::{query, to_upper_camel};

fn expand(attr: &str, item: &str) -> syn::Result<String> {
    let attr: TokenStream = attr.parse().expect("test attribute tokens parse");
    let item: TokenStream = item.parse().expect("test item tokens parse");

    query(attr, item).map(|tokens| tokens.to_string())
}

fn expand_ok(attr: &str, item: &str) -> String {
    expand(attr, item).expect("expansion succeeds")
}

fn expand_err(attr: &str, item: &str) -> String {
    match expand(attr, item) {
        Ok(tokens) => panic!("expected an expansion error, got: {tokens}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn camel_case_names() {
    assert_eq!(to_upper_camel("user_posts"), "UserPosts");
    assert_eq!(to_upper_camel("item"), "Item");
    assert_eq!(to_upper_camel("top_stories_v2"), "TopStoriesV2");
}

#[test]
fn multiple_params_form_a_tuple_key() {
    let out = expand_ok(
        "",
        "async fn user_posts(a: u64, b: u32) -> Result<u8, E> { todo!() }",
    );

    assert!(out.contains("type Key = (u64 , u32 ,)"), "{out}");
    assert!(out.contains("struct UserPostsQuery"), "{out}");
}

#[test]
fn single_param_is_the_key_itself() {
    let out = expand_ok("", "async fn item(id: u64) -> u8 { 1 }");

    assert!(out.contains("type Key = u64"), "{out}");
}

#[test]
fn default_executor_is_background() {
    let out = expand_ok("", "async fn item(id: u64) -> u8 { 1 }");

    assert!(
        out.contains(":: gpui_fetch :: Background as :: gpui_fetch :: Executor"),
        "{out}"
    );
}

#[test]
fn executor_option_selects_executor() {
    let out = expand_ok("executor = my::Exec", "async fn item(id: u64) -> u8 { 1 }");

    assert!(
        out.contains("< my :: Exec as :: gpui_fetch :: Executor >"),
        "{out}"
    );
}

#[test]
fn async_app_param_implies_local_and_is_not_a_key() {
    let out = expand_ok("", "async fn f(cx: &mut AsyncApp, id: u64) -> u8 { 1 }");

    assert!(out.contains("cx . spawn"), "{out}");
    assert!(out.contains("type Key = u64"), "{out}");
}

#[test]
fn result_alias_is_split_by_query_result() {
    let out = expand_ok("", "async fn f(id: u64) -> anyhow::Result<u8> { todo!() }");

    assert!(
        out.contains(
            "< anyhow :: Result < u8 > as :: gpui_fetch :: __private :: QueryResult > :: Err"
        ),
        "{out}"
    );
}

#[test]
fn plain_output_is_infallible() {
    let out = expand_ok("", "async fn f(id: u64) -> u8 { 1 }");

    assert!(
        out.contains("type Error = :: core :: convert :: Infallible"),
        "{out}"
    );
}

#[test]
fn crate_option_reroots_paths() {
    let out = expand_ok("crate = ::my_fetch", "async fn f(id: u64) -> u8 { 1 }");

    assert!(
        out.contains("impl :: my_fetch :: Query for FQuery"),
        "{out}"
    );
    assert!(!out.contains(":: gpui_fetch ::"), "{out}");
}

#[test]
fn name_and_keep_alive_options_apply() {
    let out = expand_ok("name = Stories, keep_alive", "async fn f() -> u8 { 1 }");

    assert!(out.contains("struct Stories"), "{out}");
    assert!(out.contains("const KEEP_ALIVE : bool = true"), "{out}");
    assert!(out.contains("type Key = ()"), "{out}");
}

#[test]
fn rejects_reference_params() {
    let err = expand_err("", "async fn f(s: &str) {}");

    assert!(err.contains("must be owned"), "{err}");
}

#[test]
fn rejects_sync_fns() {
    let err = expand_err("", "fn f() {}");

    assert!(err.contains("async fn"), "{err}");
}

#[test]
fn rejects_executor_with_local() {
    let err = expand_err("local, executor = X", "async fn f() {}");

    assert!(err.contains("mutually exclusive"), "{err}");
}

#[test]
fn rejects_unknown_options() {
    let err = expand_err("cache_time = 5", "async fn f() {}");

    assert!(err.contains("unsupported #[query] option"), "{err}");
}
