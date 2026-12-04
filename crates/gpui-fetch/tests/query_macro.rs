#![allow(dead_code)]

use std::convert::Infallible;

use gpui::{
    AnyElement, App, AsyncApp, Global, IntoElement, ParentElement, RenderOnce, TestAppContext,
    Window, div,
};

use gpui_fetch::{
    Background, Executor, Failed, Loading, Query, Ready, Stage, query, render_stage, stage_view,
};

/// Error returned by the failing test query.
#[derive(Debug, PartialEq)]
struct Offline;

#[query]
async fn doubled(value: u32) -> Result<u32, Offline> {
    Ok(value * 2)
}

#[query(name = Unreachable)]
async fn unreachable(id: u64, label: String) -> Result<String, Offline> {
    let _ = (id, label);

    Err(Offline)
}

#[query(local)]
async fn plain(value: u32) -> u32 {
    value + 1
}

#[query]
async fn with_app(_cx: &mut AsyncApp, value: u32) -> u32 {
    value
}

/// App state an `#[app]` parameter reads.
#[derive(Clone)]
struct Scale(u32);

impl Global for Scale {}

#[query]
async fn scaled(#[app] scale: Scale, value: u32) -> u32 {
    scale.0 * value
}

#[query]
async fn named_cx(cx: u32, #[app] scale: Scale) -> u32 {
    cx * scale.0
}

#[query]
async fn offloaded(cx: &mut AsyncApp, value: u32) -> u32 {
    let scale = cx.try_read_global(|scale: &Scale, _| scale.0).unwrap_or(1);

    Background::spawn_from(cx, async move { scale * value }).await
}

/// A view rendered once per stage.
struct Label<S> {
    state: S,
}

stage_view!(Label);

impl RenderOnce for Label<Loading<u32>> {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().child("loading")
    }
}

impl RenderOnce for Label<Ready<u32>> {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().child(self.state.data().to_string())
    }
}

impl RenderOnce for Label<Failed<u32, Offline>> {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().child("failed")
    }
}

fn render(stage: Stage<u32, Offline>) -> AnyElement {
    render_stage!(stage, state => Label { state })
}

#[test]
fn generated_types_follow_the_signature() {
    fn assert_query<Q: Query<Key = K, Output = O, Error = E>, K, O, E>() {}

    assert_query::<DoubledQuery, u32, u32, Offline>();
    assert_query::<Unreachable, (u64, String), String, Offline>();
    assert_query::<PlainQuery, u32, u32, Infallible>();
    assert_query::<WithAppQuery, u32, u32, Infallible>();
    assert_query::<ScaledQuery, u32, u32, Infallible>();
    assert_query::<NamedCxQuery, u32, u32, Infallible>();
    assert_eq!(DoubledQuery::NAME, "doubled");
}

#[gpui::test]
fn accessor_fetches_through_the_executor(cx: &mut TestAppContext) {
    let ok = cx.update(|cx| doubled(cx, 21));
    let failed = cx.update(|cx| unreachable(cx, 1, "x".into()));
    let local = cx.update(|cx| plain(cx, 1));
    let app = cx.update(|cx| with_app(cx, 5));

    cx.run_until_parked();

    assert_eq!(
        ok.read_with(cx, |s, _| s.value().data().copied()),
        Some(42),
        "background query settles"
    );
    assert!(
        failed.read_with(cx, |s, _| s.value().error().is_some()),
        "error is kept"
    );
    assert_eq!(
        local.read_with(cx, |s, _| s.value().data().copied()),
        Some(2),
        "local query settles"
    );
    assert_eq!(
        app.read_with(cx, |s, _| s.value().data().copied()),
        Some(5),
        "AsyncApp query settles"
    );
}

#[gpui::test]
fn app_params_are_read_on_each_fetch(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Scale(2)));

    let state = cx.update(|cx| scaled(cx, 5));

    cx.run_until_parked();

    let first = state.read_with(cx, |s, _| s.value().data().copied());

    cx.update(|cx| cx.set_global(Scale(3)));
    state.update(cx, |s, cx| s.refetch(cx));
    cx.run_until_parked();

    let second = state.read_with(cx, |s, _| s.value().data().copied());

    assert_eq!(
        first,
        Some(10),
        "the fetch reads the global it started with"
    );
    assert_eq!(second, Some(15), "a refetch reads the global again");
}

#[gpui::test]
fn async_app_queries_hand_work_to_an_executor(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Scale(4)));

    let state = cx.update(|cx| offloaded(cx, 3));

    cx.run_until_parked();

    let data = state.read_with(cx, |s, _| s.value().data().copied());

    assert_eq!(
        data,
        Some(12),
        "the body reads app state, then awaits the spawned work"
    );
}
