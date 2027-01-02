use std::sync::Arc;

use crate::resource::engine::join_rows::JoinRowValue;
use laravel::workflow::RunId;

use super::DeclaredResource;
use crate::ResourcePage;
use crate::activity_log::ActivityReach;
use crate::console::doctor::Inspection;
use crate::discussions::DiscussionKey;
use crate::export::QueuedExport;
use crate::global_search::SearchText;
use crate::import::QueuedImport;
use crate::navigation::Badge;
use crate::records::search::FoundRecord;
use crate::resource::engine::ResourceEngine;
use crate::resource::engine::writes::RecordVersions;
use crate::resource::{BoxFuture, ErasedRecord, FormRecord, ModelQuery, Resource};
use crate::schema;
use crate::table::ReorderColumn;

/// The resource that a declared resource's capabilities hand the typed code of `#[halogen::resource]`.
pub type Declared<'a, U> = &'a DeclaredResource<'a, U>;

/// The related resources of a request, by relationship.
pub type Related<'a, U> = &'a [(&'a str, &'a dyn crate::Resource<U>)];

/// What a declared resource does through its model, its user and its configuration, which
/// `#[halogen::resource]` and `#[halogen::relation_manager]` implement for each resource. The panel reaches
/// it through [`DeclaredResource`] alone.
pub trait TypedResource<U>: Send + Sync {
    /// The engine that reads and writes the model's records for `user`, or a guest.
    fn engine<'a>(&'a self, resource: Declared<'a, U>, user: Option<&'a U>) -> Box<dyn ResourceEngine + 'a>;

    /// `query` narrowed to the records that `user`, or a guest, reaches through the resource.
    fn scope(&self, user: Option<&U>, query: ModelQuery) -> ModelQuery;

    /// As [`ResourceAuthorization::scope_under`](crate::resource::ResourceAuthorization::scope_under).
    fn scope_under(
        &self,
        user: Option<&U>,
        query: ModelQuery,
        parent: &dyn Resource<U>,
        owner: &ErasedRecord<'_>,
    ) -> ModelQuery {
        let _ = (parent, owner);
        self.scope(user, query)
    }

    /// The record of `key` that `user` reaches, as a record of `slug`, locked for update when `locked`, or a 404.
    fn find<'a>(
        &'a self,
        slug: &'a str,
        user: &'a U,
        key: &'a str,
        locked: bool,
    ) -> BoxFuture<'a, ErasedRecord<'static>>;

    /// The title that the resource gives `record`, over its title column's.
    fn own_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>>;

    /// The title of `record` as its write events carry it.
    fn reported_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>>;

    /// The column that titles the records in their write events, or none when it is a secret column or a password.
    fn reported_column(&self) -> Option<&'static str>;

    /// Whether the resource gives its records a title of its own.
    fn has_own_title(&self) -> bool;

    /// Whether the resource's `query` hook, or its parent, narrows the records that a user reaches. A store's are the
    /// ones that it answers with.
    fn narrows_query(&self) -> bool {
        true
    }

    /// The View page of the record of `key`.
    fn view_record<'a>(
        &'a self,
        resource: Declared<'a, U>,
        user: Option<&'a U>,
        key: &'a str,
        related: Related<'a, U>,
    ) -> BoxFuture<'a, FormRecord>;

    /// The records of `keys` that the resource reaches, each with the relations and the aggregates that the View page's
    /// entries show, and whether the user may view the records of each relation.
    fn viewed_records<'a>(
        &'a self,
        resource: Declared<'a, U>,
        user: &'a U,
        keys: &'a [String],
        related: Related<'a, U>,
    ) -> BoxFuture<'a, (Vec<ErasedRecord<'static>>, bool)> {
        let _ = (resource, user, keys, related);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// The edit page of the record of `key`.
    fn edit_record<'a>(&'a self, resource: Declared<'a, U>, user: &'a U, key: &'a str) -> BoxFuture<'a, FormRecord>;

    /// The states of the entries of the infolist's lazy `section`.
    fn lazy_entries<'a>(
        &'a self,
        resource: Declared<'a, U>,
        user: Option<&'a U>,
        key: &'a str,
        section: &'a str,
        related: Related<'a, U>,
    ) -> BoxFuture<'a, schema::EntryStates>;

    /// The join row of a relation manager's record, which the manager's form edits beside it. None by default.
    fn join_row(&self) -> Option<&JoinRowValue> {
        None
    }

    /// The versions that the records keep themselves, as a store's may. None by default, and the engine hashes a
    /// record's edit values, or reads its version column.
    fn versions(&self) -> Option<&dyn RecordVersions> {
        None
    }

    /// Deletes `record` through the model, or the replaced delete.
    fn delete_model<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()> {
        let _ = user;
        Box::pin(async move {
            Err(laravel::Error::msg(format!(
                "the resource deletes none of the records of `{}`",
                record.resource()
            )))
        })
    }

    /// The heading of `page`, or `None` when the resource words none.
    fn page_heading<'a>(
        &'a self,
        user: &'a U,
        page: ResourcePage<'a, ErasedRecord<'a>>,
    ) -> Option<BoxFuture<'a, schema::PageHeading>> {
        let _ = (user, page);
        None
    }

    /// The badge of the navigation's item.
    fn navigation_badge<'a>(&'a self, user: &'a U) -> Option<BoxFuture<'a, Option<Badge>>> {
        let _ = user;
        None
    }

    /// `halogen:doctor`'s inspection of the model's table.
    fn doctor<'a>(&'a self, resource: Declared<'a, U>) -> Option<BoxFuture<'a, Inspection>> {
        let _ = resource;
        None
    }

    /// Of `keys`, those of records that exist, whatever the scope.
    fn existing_keys<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Vec<String>> {
        Box::pin(async move { Ok(keys.to_vec()) })
    }

    /// Writes the positions of `records`, the locked rows in their new order, that change, in one statement between the
    /// resource's `before_reorder` and `after_reorder`. The log has the record at `moved`, the one that the user moved,
    /// or the first with another position for none, and not those that made room for it.
    fn arrange<'a>(
        &'a self,
        resource: Declared<'a, U>,
        user: &'a U,
        records: Vec<ErasedRecord<'static>>,
        order: ReorderColumn,
        moved: Option<usize>,
    ) -> BoxFuture<'a, ()> {
        let _ = (resource, user, records, order, moved);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Queues the plan of an export.
    fn queue_export<'a>(&'a self, user: &'a U, export: QueuedExport) -> BoxFuture<'a, ()> {
        let _ = (user, export);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Queues the chunks of `export`, once planned.
    fn queue_export_batch<'a>(&'a self, user: &'a U, export: QueuedExport) -> BoxFuture<'a, ()> {
        let _ = (user, export);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Starts the workflow of an import.
    fn queue_import<'a>(&'a self, user: &'a U, import: QueuedImport) -> BoxFuture<'a, RunId> {
        let _ = (user, import);
        Box::pin(async { Err(laravel::abort(404)) })
    }

    /// Where the global search puts the resource's group.
    fn global_search_sort(&self) -> Option<i32> {
        None
    }

    /// The global search's group of the resource's records.
    fn search<'a>(
        &'a self,
        resource: Declared<'a, U>,
        user: &'a U,
        search: SearchText<'a>,
    ) -> BoxFuture<'a, Option<schema::GlobalSearchResultGroup>> {
        let _ = (resource, user, search);
        Box::pin(async { Ok(None) })
    }

    /// The global search's group of the records of a resource nested under `parent`.
    fn search_nested<'a>(
        &'a self,
        resource: Declared<'a, U>,
        user: &'a U,
        search: SearchText<'a>,
        parent: &'a dyn crate::Resource<U>,
    ) -> BoxFuture<'a, Option<schema::GlobalSearchResultGroup>> {
        let _ = (resource, user, search, parent);
        Box::pin(async { Ok(None) })
    }

    /// The records that the global search finds.
    fn search_records<'a>(
        &'a self,
        resource: Declared<'a, U>,
        user: &'a U,
        search: SearchText<'a>,
        withheld: &'a [&'static str],
    ) -> BoxFuture<'a, Vec<FoundRecord>> {
        let _ = (resource, user, search, withheld);
        Box::pin(async { Ok(Vec::new()) })
    }

    /// What `user` reaches of the records of `keys` in the activity log, under `parent` for a nested resource.
    fn activity_reach<'a>(
        &'a self,
        resource: Declared<'a, U>,
        user: &'a U,
        keys: &'a [String],
        parent: Option<&'a dyn crate::Resource<U>>,
    ) -> BoxFuture<'a, Vec<ActivityReach>> {
        let _ = (resource, user, parent);
        Box::pin(async move { Ok(vec![ActivityReach::Gone; keys.len()]) })
    }

    /// The record of `user`'s scope that a discussion's `key` names, as a record of `slug`.
    fn discussed<'a>(
        &'a self,
        slug: &'a str,
        user: &'a U,
        key: DiscussionKey<'a>,
    ) -> BoxFuture<'a, Option<ErasedRecord<'static>>> {
        let _ = (slug, user, key);
        Box::pin(async { Ok(None) })
    }

    /// The user of `key`, as the development server finds them.
    fn find_user<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Option<U>> {
        let _ = key;
        Box::pin(async { Ok(None) })
    }

    /// The same resource under `parent`, a record of the resource that it nests under.
    fn nest(&self, parent: ErasedRecord<'static>) -> laravel::Result<Arc<dyn TypedResource<U>>> {
        let _ = parent;
        Err(laravel::abort(404))
    }

    /// The same resource under each record that the user reaches through `parents`, the resource that it nests under.
    /// None for one that isn't nested.
    fn under_any(&self, parents: &Arc<dyn Resource<U>>) -> Option<Arc<dyn TypedResource<U>>> {
        let _ = parents;
        None
    }
}
