use super::*;

#[test]
fn default_is_loading_without_data() {
    let value = AsyncValue::<u32, String>::default();

    assert!(value.is_loading(), "a fresh value starts loading");
    assert_eq!(value.data(), None, "a fresh value has no data");
    assert_eq!(value.error(), None, "a fresh value has no error");
}

#[test]
fn reload_keeps_ready_data_as_stale() {
    let mut value = AsyncValue::<u32, String>::default();

    value.settle(Ok(7));
    value.reload();

    assert!(value.is_loading(), "reload starts a load");
    assert_eq!(value.data(), Some(&7), "reload keeps the last data");
}

#[test]
fn failure_keeps_stale_data_and_records_error() {
    let mut value = AsyncValue::<u32, String>::default();

    value.settle(Ok(7));
    value.reload();
    value.settle(Err("offline".into()));

    assert_eq!(value.data(), Some(&7), "a failure keeps the last data");
    assert_eq!(
        value.error().map(String::as_str),
        Some("offline"),
        "a failure records its error"
    );
}

#[test]
fn success_after_failure_clears_error() {
    let mut value = AsyncValue::<u32, String>::default();

    value.settle(Err("offline".into()));
    value.reload();
    value.settle(Ok(9));

    assert_eq!(value.error(), None, "success clears the error");
    assert_eq!(value.data(), Some(&9), "success replaces the data");
}

#[test]
fn stage_matches_state() {
    let mut value = AsyncValue::<u32, String>::default();

    assert!(
        matches!(value.stage(), Stage::Loading(ref s) if s.stale().is_none()),
        "loading"
    );

    value.settle(Ok(3));

    assert!(
        matches!(value.stage(), Stage::Ready(ref s) if *s.data() == 3),
        "ready"
    );

    value.settle(Err("boom".into()));

    let Stage::Failed(failed) = value.stage() else {
        panic!("expected a failed stage after an error");
    };

    assert_eq!(failed.error(), "boom", "failed stage exposes the error");
    assert_eq!(
        failed.stale(),
        Some(&3),
        "failed stage exposes the stale data"
    );
}
