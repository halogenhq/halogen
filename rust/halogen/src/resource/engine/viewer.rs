use std::any::{Any, TypeId, type_name};
use std::fmt;
use std::sync::Arc;

use laravel::db::Condition;
use serde_json::{Map, Value};

use crate::PanelUser;
use crate::entries::PeekSpec;
use crate::macro_support::{table_for, untrashed_condition};
use crate::resource::{BoxFuture, ErasedRecord, RecordOptions, UserTable};
use crate::schema;
use crate::table::TableSpec;
use crate::table::columns::select_column::label_related_cells;

/// A panel's user with its type erased, as the engine hands it to the closures of a declaration.
#[derive(Clone, Copy)]
pub struct ErasedUser<'a> {
    user: &'a (dyn Any + Send + Sync),
    type_name: &'static str,
}

impl<'a> ErasedUser<'a> {
    pub(crate) fn new<U: Any + Send + Sync>(user: &'a U) -> Self {
        Self {
            user,
            type_name: type_name::<U>(),
        }
    }

    pub(crate) fn type_name(self) -> &'static str {
        self.type_name
    }

    pub(crate) fn downcast_ref<U: Any>(self) -> Option<&'a U> {
        self.user.downcast_ref()
    }

    pub(crate) fn as_any(self) -> &'a (dyn Any + Send + Sync) {
        self.user
    }
}

impl fmt::Debug for ErasedUser<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("ErasedUser").field(&self.type_name).finish()
    }
}

/// Who reads a resource's records, a panel's user or a guest, as the [`Option`] of the user that the
/// generated code holds.
pub trait Viewer: Send + Sync {
    /// The user, unless a guest reads.
    fn user(&self) -> Option<ErasedUser<'_>>;

    /// `table` as they see it.
    fn table<'a>(&'a self, table: &'a TableSpec) -> BoxFuture<'a, Arc<UserTable>>;

    /// The message of `key` in the panel's catalogs, with `replacements` in their places.
    fn trans<'a>(&'a self, key: &'a str, replacements: &'a [(&'a str, &'a str)]) -> BoxFuture<'a, String>;

    /// The condition that keeps the records of `model` out of the trash, if their resource keeps one.
    fn untrashed(&self, model: TypeId) -> BoxFuture<'_, Option<Condition>>;

    /// Labels the cells of `table`'s relationship selects in a page of `records`.
    fn label_related_cells<'a>(&'a self, table: &'a TableSpec, records: &'a mut Value) -> BoxFuture<'a, ()>;

    /// The first related records that `options` finds, through the related model's resource in the panel: none
    /// for a guest, and for a user whom it doesn't allow to `view_any`.
    fn related_options<'a>(&'a self, options: &'a RecordOptions) -> BoxFuture<'a, Vec<schema::SelectOption>>;

    /// For each of `keys`, JSON values of the key of the model `model`, the URL of the page of its
    /// record that they may open, through the model's resource in the panel. None for a guest.
    fn record_links<'a>(&'a self, model: TypeId, keys: &'a [Value]) -> BoxFuture<'a, Vec<Option<String>>>;

    /// For each of `keys`, JSON values of the key of the model `model`, the URL that answers `peek` of its
    /// record, through the model's resource in the panel, when they may view it. None for a guest.
    fn peek_links<'a>(
        &'a self,
        model: TypeId,
        peek: &'a PeekSpec,
        keys: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<String>>>;

    /// What `table`'s row expansion shows them of `record`.
    fn expansion_states<'a>(
        &'a self,
        table: &'a TableSpec,
        record: &'a ErasedRecord<'a>,
        attributes: &'a Map<String, Value>,
    ) -> BoxFuture<'a, Option<schema::EntryStates>>;
}

impl<U: PanelUser> Viewer for Option<&U> {
    fn user(&self) -> Option<ErasedUser<'_>> {
        self.map(ErasedUser::new)
    }

    fn table<'a>(&'a self, table: &'a TableSpec) -> BoxFuture<'a, Arc<UserTable>> {
        Box::pin(table_for(table, *self))
    }

    fn trans<'a>(&'a self, key: &'a str, replacements: &'a [(&'a str, &'a str)]) -> BoxFuture<'a, String> {
        Box::pin(async move {
            let panel = crate::panel::current::<U>().await?;
            let replacements: Vec<(&str, &dyn fmt::Display)> =
                replacements.iter().map(|(name, value)| (*name, value as _)).collect();
            Ok(panel.trans(key, &replacements))
        })
    }

    fn untrashed(&self, model: TypeId) -> BoxFuture<'_, Option<Condition>> {
        Box::pin(untrashed_condition::<U>(model))
    }

    fn label_related_cells<'a>(&'a self, table: &'a TableSpec, records: &'a mut Value) -> BoxFuture<'a, ()> {
        Box::pin(label_related_cells(table, *self, records))
    }

    fn related_options<'a>(&'a self, options: &'a RecordOptions) -> BoxFuture<'a, Vec<schema::SelectOption>> {
        Box::pin(async move {
            let Some(user) = *self else {
                return Ok(Vec::new());
            };
            let panel = crate::panel::current::<U>().await?;
            let Some(related) = options.model().and_then(|model| panel.resource_of(model)) else {
                return Ok(Vec::new());
            };
            if !related.authorization().can_view_any(Some(user)).await?
                || panel.refused_offer(&**related).await?.is_some()
            {
                return Ok(Vec::new());
            }
            Ok(related.reads().record_options(user, options).await?.into_items())
        })
    }

    fn record_links<'a>(&'a self, model: TypeId, keys: &'a [Value]) -> BoxFuture<'a, Vec<Option<String>>> {
        Box::pin(async move {
            let Some(user) = *self else {
                return Ok(vec![None; keys.len()]);
            };
            let panel = crate::panel::current::<U>().await?;
            match panel.unnested_resource_of(model) {
                Some(related) => related.reads().record_links(user, keys).await,
                None => Ok(vec![None; keys.len()]),
            }
        })
    }

    fn peek_links<'a>(
        &'a self,
        model: TypeId,
        peek: &'a PeekSpec,
        keys: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<String>>> {
        Box::pin(async move {
            let Some(user) = *self else {
                return Ok(vec![None; keys.len()]);
            };
            let panel = crate::panel::current::<U>().await?;
            let related = panel.unnested_resource_of(model);
            let Some((related, infolist)) = related.and_then(|related| Some((related, related.schema().infolist()?)))
            else {
                return Ok(vec![None; keys.len()]);
            };
            let pages = related.reads().peek_links(user, keys).await?.into_iter();
            Ok(pages.map(|page| Some(peek.url(&page?, infolist))).collect())
        })
    }

    fn expansion_states<'a>(
        &'a self,
        table: &'a TableSpec,
        record: &'a ErasedRecord<'a>,
        attributes: &'a Map<String, Value>,
    ) -> BoxFuture<'a, Option<schema::EntryStates>> {
        Box::pin(table.expansion_states(*self, record, attributes))
    }
}
