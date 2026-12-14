//! The trash of a resource whose model soft-deletes its records, as
//! `#[halogen::resource(soft_deletes = Comment::deleted_at)]` declares it: the condition that keeps
//! a record out of it, and a [`TrashedFilter`](crate::table::TrashedFilter)'s choice.

use laravel::db::Builder;
use laravel::model::Column;
use laravel::time::Timestamp;

use crate::table::Trashed;

/// The column of a model's records' deletion time, which a soft delete sets and a restore clears.
pub type DeletedAt<M> = Column<M, Option<Timestamp>>;

/// `builder` without the records in the trash of `deleted_at`, or as it is for a model that keeps
/// no trash.
pub fn untrashed<M>(builder: Builder<M>, deleted_at: Option<DeletedAt<M>>) -> Builder<M> {
    match deleted_at {
        Some(column) => builder.filter(column.is_null()),
        None => builder,
    }
}

/// `builder`'s records outside the trash of `deleted_at`, or as a `TrashedFilter` asks, with them or
/// only them. A model that keeps no trash has every record, whatever the filter asks.
pub fn trashed_scope<M>(builder: Builder<M>, deleted_at: Option<DeletedAt<M>>, trashed: Option<Trashed>) -> Builder<M> {
    let Some(column) = deleted_at else {
        return builder;
    };
    match trashed {
        None => builder.filter(column.is_null()),
        Some(Trashed::With) => builder,
        Some(Trashed::Only) => builder.filter(column.is_not_null()),
    }
}
