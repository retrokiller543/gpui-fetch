use std::rc::Rc;

use crate::stage::{Failed, Loading, Ready, Stage};

/// The state of a value loaded asynchronously; stale data survives reloads and failures.
///
/// Data and errors sit behind [`Rc`] so that a [`Stage`] snapshot, and the stale data carried
/// into the next state, cost a reference count rather than a clone of `T` or `E`.
#[derive(Debug)]
pub enum AsyncValue<T, E> {
    /// A load is in flight.
    Loading {
        /// Data from the last successful load, if any.
        stale: Option<Rc<T>>,
    },
    /// The last load succeeded.
    Ready(Rc<T>),
    /// The last load failed.
    Failed {
        /// Why the load failed.
        error: Rc<E>,
        /// Data from the last successful load, if any.
        stale: Option<Rc<T>>,
    },
}

impl<T, E> AsyncValue<T, E> {
    /// Returns the current data, or the stale data kept while loading or after a failure.
    pub fn data(&self) -> Option<&T> {
        match self {
            Self::Ready(data) => Some(data),
            Self::Loading { stale } | Self::Failed { stale, .. } => stale.as_deref(),
        }
    }

    /// Returns a shared handle to the current or stale data, for keeping it while `cx` is
    /// borrowed mutably (the [`AsyncValue::data`] reference borrows the state's entity).
    pub fn shared(&self) -> Option<Rc<T>> {
        match self {
            Self::Ready(data) => Some(Rc::clone(data)),
            Self::Loading { stale } | Self::Failed { stale, .. } => stale.clone(),
        }
    }

    /// Returns the error of the last load, if it failed.
    pub fn error(&self) -> Option<&E> {
        match self {
            Self::Failed { error, .. } => Some(error),
            Self::Loading { .. } | Self::Ready(_) => None,
        }
    }

    /// Returns `true` while a load is in flight.
    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading { .. })
    }

    /// Moves into [`AsyncValue::Loading`], keeping the current or stale data.
    pub fn reload(&mut self) {
        let stale = self.shared();

        *self = Self::Loading { stale };
    }

    /// Settles a load: success replaces the data, failure keeps the current or stale data.
    pub fn settle(&mut self, result: Result<T, E>) {
        *self = match result {
            Ok(data) => Self::Ready(Rc::new(data)),
            Err(error) => Self::Failed {
                error: Rc::new(error),
                stale: self.shared(),
            },
        };
    }

    /// Converts the state into a typed snapshot, cloning only `Rc` handles.
    pub fn stage(&self) -> Stage<T, E> {
        match self {
            Self::Loading { stale } => Stage::Loading(Loading::new(stale.clone())),
            Self::Ready(data) => Stage::Ready(Ready::new(Rc::clone(data))),
            Self::Failed { error, stale } => {
                Stage::Failed(Failed::new(Rc::clone(error), stale.clone()))
            }
        }
    }
}

impl<T, E> Default for AsyncValue<T, E> {
    fn default() -> Self {
        Self::Loading { stale: None }
    }
}

#[cfg(test)]
mod tests;
