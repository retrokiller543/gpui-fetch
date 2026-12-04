use std::sync::atomic::{AtomicUsize, Ordering};

use gpui::TestAppContext;

use super::*;

/// Declares a query that counts its fetches and settles with `$outcome(key, fetch_number)`.
macro_rules! counting_query {
    ($name:ident, keep_alive = $keep_alive:expr, $outcome:expr) => {
        /// Test query that counts its fetches.
        struct $name;

        impl $name {
            fn fetches() -> &'static AtomicUsize {
                static FETCHES: AtomicUsize = AtomicUsize::new(0);

                &FETCHES
            }
        }

        impl Query for $name {
            type Key = u32;
            type Output = u32;
            type Error = String;

            const KEEP_ALIVE: bool = $keep_alive;

            fn fetch(key: u32, cx: &mut App) -> Task<Result<u32, String>> {
                let outcome: fn(u32, usize) -> Result<u32, String> = $outcome;
                let number = Self::fetches().fetch_add(1, Ordering::SeqCst) + 1;

                cx.background_executor()
                    .spawn(async move { outcome(key, number) })
            }
        }
    };
}

counting_query!(Dedup, keep_alive = false, |key, _| Ok(key));
counting_query!(Settles, keep_alive = false, |key, _| Ok(key * 10));
counting_query!(Disposes, keep_alive = false, |key, _| Ok(key));
counting_query!(KeepsAlive, keep_alive = true, |key, _| Ok(key));
counting_query!(Refetches, keep_alive = false, |key, _| Ok(key * 10));
counting_query!(
    FailsSecond,
    keep_alive = false,
    |key, number| match number {
        1 => Ok(key),
        _ => Err(format!("fetch {number} failed")),
    }
);

fn fetches_of(counter: &AtomicUsize) -> usize {
    counter.load(Ordering::SeqCst)
}

#[gpui::test]
fn same_key_shares_one_state_and_fetch(cx: &mut TestAppContext) {
    let first = cx.update(|cx| cx.query::<Dedup>(1));
    let second = cx.update(|cx| cx.query::<Dedup>(1));
    let other = cx.update(|cx| cx.query::<Dedup>(2));

    assert_eq!(
        first.entity_id(),
        second.entity_id(),
        "equal keys share one state"
    );
    assert_ne!(
        first.entity_id(),
        other.entity_id(),
        "different keys get their own state"
    );
    assert_eq!(
        fetches_of(Dedup::fetches()),
        2,
        "one fetch per distinct key"
    );
}

#[gpui::test]
fn fetch_settles_into_ready(cx: &mut TestAppContext) {
    let state = cx.update(|cx| cx.query::<Settles>(4));
    let loading = state.read_with(cx, |s, _| s.value().is_loading());

    cx.run_until_parked();

    let data = state.read_with(cx, |s, _| s.value().data().copied());

    assert!(loading, "a new state starts loading");
    assert_eq!(data, Some(40), "the state settles with the fetched value");
}

#[gpui::test]
fn dropping_last_handle_disposes_state(cx: &mut TestAppContext) {
    let state = cx.update(|cx| cx.query::<Disposes>(1));

    cx.run_until_parked();
    drop(state);
    cx.run_until_parked();

    let _again = cx.update(|cx| cx.query::<Disposes>(1));

    assert_eq!(
        fetches_of(Disposes::fetches()),
        2,
        "a disposed key fetches again"
    );
}

#[gpui::test]
fn keep_alive_survives_dropped_handles(cx: &mut TestAppContext) {
    let state = cx.update(|cx| cx.query::<KeepsAlive>(1));

    cx.run_until_parked();
    drop(state);
    cx.run_until_parked();

    let _again = cx.update(|cx| cx.query::<KeepsAlive>(1));

    assert_eq!(
        fetches_of(KeepsAlive::fetches()),
        1,
        "a kept-alive key is not fetched again"
    );
}

#[gpui::test]
fn refetch_keeps_stale_data_while_loading(cx: &mut TestAppContext) {
    let state = cx.update(|cx| cx.query::<Refetches>(2));

    cx.run_until_parked();
    state.update(cx, |s, cx| s.refetch(cx));

    let loading = state.read_with(cx, |s, _| s.value().is_loading());
    let stale = state.read_with(cx, |s, _| s.value().data().copied());

    assert!(loading, "refetch starts a load");
    assert_eq!(stale, Some(20), "refetch keeps the previous data as stale");
    assert_eq!(fetches_of(Refetches::fetches()), 2, "refetch fetches again");
}

#[gpui::test]
fn failed_refetch_keeps_stale_data(cx: &mut TestAppContext) {
    let state = cx.update(|cx| cx.query::<FailsSecond>(3));

    cx.run_until_parked();
    state.update(cx, |s, cx| s.refetch(cx));
    cx.run_until_parked();

    let error = state.read_with(cx, |s, _| s.value().error().cloned());
    let stale = state.read_with(cx, |s, _| s.value().data().copied());

    assert_eq!(
        error.as_deref(),
        Some("fetch 2 failed"),
        "the failure is recorded"
    );
    assert_eq!(stale, Some(3), "the failure keeps the earlier data");
}
