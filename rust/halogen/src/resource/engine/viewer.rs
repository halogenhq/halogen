use std::any::{Any, TypeId, type_name};
use std::fmt;
use std::sync::Arc;

use laravel::db::Condition;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::PanelUser;
use crate::entries::PeekSpec;
use crate::form::input::check_relationships;
use crate::form::options::{form_option_labels, has_option_labels, related_resources};
use crate::form::{Field, FormSpec, Operation, item_fields};
use crate::macro_support::{counted_condition, table_for, tenant_condition};
use crate::resource::{BoxFuture, ErasedRecord, RecordOptions, UserTable};
use crate::schema;
use crate::schema::props::OptionLabels;
use crate::table::TableSpec;
use crate::table::columns::select_column::label_related_cells;
use crate::tenancy::TenantOwnership;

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

    /// The condition that keeps the current tenant's records of `model`, in a list of records that several tenants
    /// reach, as `listed` tells.
    fn of_tenant(&self, model: TypeId, listed: TenantOwnership) -> BoxFuture<'_, Option<Condition>>;

    /// The condition that a total over the records of `model` filters by, in a list of records that the tenants own as
    /// `listed` tells: out of the trash, and the current tenant's.
    fn counted(&self, model: TypeId, listed: TenantOwnership) -> BoxFuture<'_, Option<Condition>>;

    /// Labels the cells of `table`'s relationship selects in a page of `records`.
    fn label_related_cells<'a>(&'a self, table: &'a TableSpec, records: &'a mut Value) -> BoxFuture<'a, ()>;

    /// The first related records that `options` finds, through the related model's resource in the panel: none
    /// for a guest, and for a user whom it doesn't allow to `view_any`.
    fn related_options<'a>(&'a self, options: &'a RecordOptions) -> BoxFuture<'a, Vec<schema::SelectOption>>;

    /// Whether the relationship fields of `form` offer them the records that `values` hold. A guest is offered none.
    fn may_choose<'a>(&'a self, form: &'a FormSpec, values: &'a Map<String, Value>) -> BoxFuture<'a, bool>;

    /// What `form`, a filter's, shows them of `values`, with the labels of the records that they hold.
    fn filter_form<'a>(&'a self, form: &'a FormSpec, values: Map<String, Value>) -> BoxFuture<'a, schema::FilterForm>;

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

    fn of_tenant(&self, model: TypeId, listed: TenantOwnership) -> BoxFuture<'_, Option<Condition>> {
        tenant_condition::<U>(model, listed)
    }

    fn counted(&self, model: TypeId, listed: TenantOwnership) -> BoxFuture<'_, Option<Condition>> {
        counted_condition::<U>(model, listed)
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

    fn may_choose<'a>(&'a self, form: &'a FormSpec, values: &'a Map<String, Value>) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let is_chosen = |field: &Field, values: &Map<String, Value>| {
                field.record_options().next().is_some()
                    && values.get(field.name()).is_some_and(|value| !value.is_null())
            };
            let items = item_fields(form.fields(), values);
            if !form.fields().any(|field| is_chosen(field, values))
                && !items.iter().any(|item| is_chosen(item.field, item.values))
            {
                return Ok(true);
            }
            let Some(user) = *self else {
                return Ok(false);
            };
            let panel = crate::panel::current::<U>().await?;
            let related = related_resources(&panel, form);
            match check_relationships(form, user, values, &related, None, None, None, Operation::Create).await {
                Ok(()) => Ok(true),
                Err(error) if error.downcast_ref::<InvalidInput>().is_some() => Ok(false),
                Err(error) => Err(error),
            }
        })
    }

    fn filter_form<'a>(
        &'a self,
        form: &'a FormSpec,
        mut values: Map<String, Value>,
    ) -> BoxFuture<'a, schema::FilterForm> {
        Box::pin(async move {
            let Some(user) = *self else {
                form.guest_access().await?.unseen().leave_out_of(&mut values);
                return Ok(schema::FilterForm {
                    values,
                    option_labels: OptionLabels::default(),
                });
            };
            form.field_access(user).await?.unseen().leave_out_of(&mut values);
            let option_labels = if has_option_labels(form) {
                let panel = crate::panel::current::<U>().await?;
                form_option_labels(Some(&panel), user, form, &values, schema::Operation::Create).await?
            } else {
                OptionLabels::default()
            };
            Ok(schema::FilterForm { values, option_labels })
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
