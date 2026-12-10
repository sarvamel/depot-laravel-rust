//! Typed collections over a depot store.

use std::{fmt, marker::PhantomData};

use crate::services::store::Depot;

mod all;
mod blocking;
mod canonical;
mod contains;
mod count;
mod delete;
mod filter;
mod get;
mod ids;
mod name;
mod put;

/// A typed view of records that share a collection name.
///
/// The collection name is one lowercase segment. Record ids are one segment
/// too, so `users/01j9abc` is the canonical key of `users.put("01j9abc", ..)`.
pub struct Collection<T> {
    depot: Depot,
    name: String,
    marker: PhantomData<fn() -> T>,
}

impl<T> Collection<T> {
    pub(crate) fn new(depot: Depot, name: &str) -> Self {
        Self {
            depot,
            name: name.to_owned(),
            marker: PhantomData,
        }
    }
}

impl<T> Clone for Collection<T> {
    fn clone(&self) -> Self {
        Self {
            depot: self.depot.clone(),
            name: self.name.clone(),
            marker: PhantomData,
        }
    }
}

impl<T> fmt::Debug for Collection<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Collection")
            .field("name", &self.name)
            .field("depot", &self.depot)
            .finish()
    }
}
