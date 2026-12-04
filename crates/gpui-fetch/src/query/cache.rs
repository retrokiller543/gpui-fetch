use std::any::{Any, TypeId};
use std::collections::HashMap;

use gpui::{AnyEntity, App, Context, Entity, Global, WeakEntity};

use super::{Query, QueryState};

type Slot<Q> = HashMap<<Q as Query>::Key, WeakEntity<QueryState<Q>>>;

/// Weak handles to every live [`QueryState`], one slot per query type.
#[derive(Default)]
struct QueryCache(HashMap<TypeId, Box<dyn Any>>);

/// Strong handles to the states of `keep_alive` queries.
#[derive(Default)]
struct KeepAlive(Vec<AnyEntity>);

impl Global for QueryCache {}

impl Global for KeepAlive {}

pub(super) fn lookup<Q: Query>(cx: &mut App, key: &Q::Key) -> Option<Entity<QueryState<Q>>> {
    slot::<Q>(cx).get(key).and_then(WeakEntity::upgrade)
}

pub(super) fn insert<Q: Query>(cx: &mut App, key: Q::Key, entity: &Entity<QueryState<Q>>) {
    slot::<Q>(cx).insert(key, entity.downgrade());

    if Q::KEEP_ALIVE {
        cx.default_global::<KeepAlive>()
            .0
            .push(entity.clone().into_any());
    }
}

/// Removes the state's slot entry once it is released, so dropped keys do not accumulate.
pub(super) fn evict_on_release<Q: Query>(cx: &mut Context<QueryState<Q>>) {
    cx.on_release(|state, cx| {
        let slot = slot::<Q>(cx);
        let released = slot
            .get(&state.key)
            .is_some_and(|weak| weak.upgrade().is_none());

        if released {
            slot.remove(&state.key);
        }
    })
    .detach();
}

fn slot<Q: Query>(cx: &mut App) -> &mut Slot<Q> {
    cx.default_global::<QueryCache>()
        .0
        .entry(TypeId::of::<Q>())
        .or_insert_with(|| Box::new(Slot::<Q>::new()))
        .downcast_mut::<Slot<Q>>()
        .expect("query cache slots are keyed by the TypeId of their query")
}
