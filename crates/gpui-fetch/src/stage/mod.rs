use std::rc::Rc;

mod macros;

/// A typed snapshot of an [`AsyncValue`](crate::AsyncValue).
///
/// Match on it once (or use [`render_stage!`](crate::render_stage)) and hand each state to a
/// view generic over its state, so that each stage gets its own `RenderOnce` impl and reading
/// data in [`Ready`] cannot fail.
#[derive(Debug)]
pub enum Stage<T, E> {
    /// A load is in flight.
    Loading(Loading<T>),
    /// The value is available.
    Ready(Ready<T>),
    /// The last load failed.
    Failed(Failed<T, E>),
}

/// Type-state: a load is in flight, possibly with stale data from an earlier success.
#[derive(Debug)]
pub struct Loading<T> {
    stale: Option<Rc<T>>,
}

/// Type-state: the value is available, so reading it cannot fail.
#[derive(Debug)]
pub struct Ready<T> {
    data: Rc<T>,
}

/// Type-state: the last load failed, possibly with stale data from an earlier success.
#[derive(Debug)]
pub struct Failed<T, E> {
    error: Rc<E>,
    stale: Option<Rc<T>>,
}

impl<T> Loading<T> {
    pub(crate) fn new(stale: Option<Rc<T>>) -> Self {
        Self { stale }
    }

    /// Data from the last successful load, if any.
    pub fn stale(&self) -> Option<&T> {
        self.stale.as_deref()
    }
}

impl<T> Ready<T> {
    pub(crate) fn new(data: Rc<T>) -> Self {
        Self { data }
    }

    /// The loaded data.
    pub fn data(&self) -> &T {
        &self.data
    }

    /// A shared handle to the loaded data, for keeping it past this snapshot.
    pub fn shared(&self) -> Rc<T> {
        Rc::clone(&self.data)
    }
}

impl<T, E> Failed<T, E> {
    pub(crate) fn new(error: Rc<E>, stale: Option<Rc<T>>) -> Self {
        Self { error, stale }
    }

    /// Why the load failed.
    pub fn error(&self) -> &E {
        &self.error
    }

    /// Data from the last successful load, if any.
    pub fn stale(&self) -> Option<&T> {
        self.stale.as_deref()
    }
}
