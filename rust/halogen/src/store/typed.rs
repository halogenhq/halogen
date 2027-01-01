use std::collections::BTreeMap;
use std::marker::PhantomData;

use serde_json::{Map, Value};

use super::declaration::{StorePages, StoreResource, StoreRules};
use super::engine::{StoreEngine, StoreSource};
use super::{Capability, RecordStore, record_key};
use crate::activity_log::ActivityReach;
use crate::activity_log::timeline::opened_pages;
use crate::form::{FormData, Operation};
use crate::macro_support::{ReadRecord, field_access, record_form};
use crate::navigation::Badge;
use crate::resource::engine::ResourceEngine;
use crate::resource::engine::writes::RecordVersions;
use crate::resource::{BoxFuture, ErasedRecord, FormRecord, ModelQuery, RecordAbility, RecordLessPage, ResourceParts};
use crate::resource::{Declared, Related, TypedResource};
use crate::schema;
use crate::table::TableAccess;
use crate::trace::Trace;
use crate::{Resource, ResourcePage};

/// What a store-backed resource does through its store, its record type and its hooks, which the declared resource
/// reaches as a model's reaches its typed code.
pub(crate) struct StoreTyped<R: StoreResource> {
    pub(super) pages: StorePages,
    pub(super) rules: Option<StoreRules<R>>,
    // The attributes that a row of the list carries: the record's key, its title, and the table's columns with their
    // descriptions.
    pub(super) index_attributes: Vec<&'static str>,
    resource: PhantomData<fn() -> R>,
}

impl<R: StoreResource> StoreTyped<R> {
    pub(super) fn new(parts: &ResourceParts<R::User>, pages: StorePages, rules: Option<StoreRules<R>>) -> Self {
        let mut index_attributes: Vec<&'static str> = [Some(parts.record.key), parts.facts.title_attribute]
            .into_iter()
            .flatten()
            .collect();
        // Every column, those that a user's access shows among them.
        let every_column = parts.table.for_access(&TableAccess::default());
        for column in every_column.iter_columns() {
            for name in std::iter::once(column.name()).chain(column.description()) {
                if !index_attributes.contains(&name) {
                    index_attributes.push(name);
                }
            }
        }
        Self {
            pages,
            rules,
            index_attributes,
            resource: PhantomData,
        }
    }
}

/// The record of the store whose key is `key`, as `user` may see it, or a 404. A store that doesn't find records has
/// none, though a program may still ask for one of its list.
pub(super) async fn find<R: StoreResource>(user: &R::User, key: &str) -> laravel::Result<R::Model> {
    if !<R::Store as RecordStore<R::User>>::CAPABILITIES.contains(&Capability::Find) {
        return Err(laravel::abort(404));
    }
    let store = laravel::resolve::<R::Store>().await?;
    store.find(key, user).await?.ok_or_else(|| laravel::abort(404))
}

// A store reads its records for a user, so a guest reaches none.
pub(super) fn member<U>(user: Option<&U>) -> laravel::Result<&U> {
    user.ok_or_else(|| laravel::abort(403))
}

// Changes `values`, the form's values of `record`, as the resource's `mutate_before_fill` does.
pub(super) async fn fill_form<R: StoreResource>(
    values: &mut Map<String, Value>,
    record: &R::Model,
    user: &R::User,
) -> laravel::Result<()> {
    if let Some(fill) = R::hooks().mutate_before_fill {
        let mut data = FormData::from_values(std::mem::take(values));
        fill(&mut data, record, user).await?;
        *values = data.into_values();
    }
    Ok(())
}

impl<R: StoreResource> StoreTyped<R> {
    // The record of the edit or View page, as a model's typed code builds it.
    async fn form_record(
        &self,
        resource: Declared<'_, R::User>,
        user: &R::User,
        read: &ReadRecord,
        operation: Operation,
        can_view: bool,
    ) -> laravel::Result<FormRecord> {
        let record = read.record();
        let row = record.downcast_ref::<R::Model>()?;
        let attributes = match resource.record.json(record)? {
            Value::Object(attributes) => attributes,
            _ => Map::new(),
        };
        let hooks = R::hooks();
        let (mut shown, entries, infolist, lazy_sections) = match (operation, &resource.infolist) {
            (Operation::View, Some(infolist)) => {
                let version = resource.edit_form().version_tag(record).await?;
                let actions = [&resource.record_actions, &resource.view_actions];
                let access = infolist.access_on(user, record, &actions, version.as_deref()).await?;
                let keys = [Some(resource.record.route_key), resource.facts.title_attribute];
                let shown: Map<String, Value> = keys
                    .into_iter()
                    .flatten()
                    .filter_map(|key| Some((key.to_owned(), attributes.get(key)?.clone())))
                    .collect();
                let entries = infolist.entry_states(record, &attributes, &access).await?;
                let lazy_sections = infolist.lazy_sections(&access);
                (Value::Object(shown), entries, Some(access), lazy_sections)
            }
            _ => {
                let access = field_access(&resource.form, user).await?;
                let entries = resource
                    .form
                    .entry_states(operation, record, &attributes, &access, can_view)
                    .await?;
                let mut shown = resource.edit_form().page_record(record).await?;
                if let Value::Object(shown) = &mut shown {
                    fill_form::<R>(shown, row, user).await?;
                }
                (shown, entries, None, Vec::new())
            }
        };
        if let Value::Object(shown) = &mut shown {
            shown.extend(entries.values);
            if let Some(title) = hooks.record_title {
                shown.insert(schema::RECORD_TITLE.to_owned(), Value::String(title(row)));
            }
        }
        let reason = match (operation, hooks.form_locked) {
            (Operation::Edit, Some(locked)) => locked(row, user).await?,
            _ => None,
        };
        let edit = resource.edit_form();
        let locked_form = record_form(resource, &edit, user, operation, record, &attributes, reason).await?;
        let mut page = FormRecord {
            model: read.clone(),
            key: resource.record.key_of(record)?,
            record: shown,
            entry_urls: entries.urls,
            header_actions: Vec::new(),
            action_states: BTreeMap::new(),
            action_badges: Default::default(),
            can_view,
            locked_form,
            infolist,
            lazy_sections,
        };
        resource.add_page_actions(user, operation, &mut page).await?;
        Ok(page)
    }
}

impl<R: StoreResource> TypedResource<R::User> for StoreTyped<R> {
    fn engine<'a>(
        &'a self,
        resource: Declared<'a, R::User>,
        user: Option<&'a R::User>,
    ) -> Box<dyn ResourceEngine + 'a> {
        Box::new(StoreEngine {
            resource,
            typed: self,
            user,
            source: StoreSource::new(resource, user),
        })
    }

    // A store's records have no model query to narrow.
    fn scope(&self, user: Option<&R::User>, query: ModelQuery) -> ModelQuery {
        let _ = user;
        query
    }

    fn find<'a>(
        &'a self,
        slug: &'a str,
        user: &'a R::User,
        key: &'a str,
        locked: bool,
    ) -> BoxFuture<'a, ErasedRecord<'static>> {
        let _ = locked;
        Box::pin(async move { Ok(ErasedRecord::owned(slug, find::<R>(user, key).await?)) })
    }

    fn own_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>> {
        R::hooks()
            .record_title
            .map(|title| record.downcast_ref::<R::Model>().map(title))
            .transpose()
    }

    fn reported_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>> {
        super::declaration::title_of::<R>(record)
    }

    fn reported_column(&self) -> Option<&'static str> {
        super::declaration::reported_column::<R>()
    }

    fn has_own_title(&self) -> bool {
        R::hooks().record_title.is_some()
    }

    fn view_record<'a>(
        &'a self,
        resource: Declared<'a, R::User>,
        user: Option<&'a R::User>,
        key: &'a str,
        related: Related<'a, R::User>,
    ) -> BoxFuture<'a, FormRecord> {
        let _ = related;
        Box::pin(async move {
            let user = member(user)?;
            let trace = Trace::new(resource.slug(), "view");
            let found = trace.query(find::<R>(user, key)).await?;
            let read = ReadRecord::new(ErasedRecord::owned(resource.slug(), found));
            read.reading(Some(user), async {
                trace
                    .authorize(resource.allows(Some(user), read.record(), RecordAbility::View))
                    .await?
                    .authorize()?;
                self.form_record(resource, user, &read, Operation::View, true).await
            })
            .await
        })
    }

    // A store's record has no relation to load, and holds no record that its user may not view.
    fn viewed_records<'a>(
        &'a self,
        resource: Declared<'a, R::User>,
        user: &'a R::User,
        keys: &'a [String],
        related: Related<'a, R::User>,
    ) -> BoxFuture<'a, (Vec<ErasedRecord<'static>>, bool)> {
        let _ = related;
        Box::pin(async move {
            let mut viewed = Vec::new();
            for key in keys {
                let record = match self.find(resource.slug(), user, key, false).await {
                    Ok(record) => record,
                    Err(error) if error.status().as_u16() == 404 => continue,
                    Err(error) => return Err(error),
                };
                if resource
                    .allows(Some(user), &record, RecordAbility::View)
                    .await?
                    .allowed()
                {
                    viewed.push(record);
                }
            }
            Ok((viewed, true))
        })
    }

    fn edit_record<'a>(
        &'a self,
        resource: Declared<'a, R::User>,
        user: &'a R::User,
        key: &'a str,
    ) -> BoxFuture<'a, FormRecord> {
        Box::pin(async move {
            if !self.pages.edit {
                return Err(laravel::abort(404));
            }
            let trace = Trace::new(resource.slug(), "edit");
            let found = trace.query(find::<R>(user, key)).await?;
            let read = ReadRecord::new(ErasedRecord::owned(resource.slug(), found));
            read.reading(Some(user), async {
                let record = read.record();
                trace
                    .authorize(resource.allows(Some(user), record, RecordAbility::Update))
                    .await?
                    .authorize()?;
                let can_view = trace
                    .authorize(resource.allows(Some(user), record, RecordAbility::View))
                    .await?
                    .allowed();
                self.form_record(resource, user, &read, Operation::Edit, can_view).await
            })
            .await
        })
    }

    fn lazy_entries<'a>(
        &'a self,
        resource: Declared<'a, R::User>,
        user: Option<&'a R::User>,
        key: &'a str,
        section: &'a str,
        related: Related<'a, R::User>,
    ) -> BoxFuture<'a, schema::EntryStates> {
        let _ = related;
        Box::pin(async move {
            let user = member(user)?;
            let trace = Trace::new(resource.slug(), "view");
            let found = trace.query(find::<R>(user, key)).await?;
            let record = ErasedRecord::new(resource.slug(), &found);
            trace
                .authorize(resource.allows(Some(user), &record, RecordAbility::View))
                .await?
                .authorize()?;
            let Some(infolist) = &resource.infolist else {
                return Ok(schema::EntryStates::default());
            };
            let Value::Object(attributes) = resource.record.json(&record)? else {
                return Ok(schema::EntryStates::default());
            };
            let access = infolist.access_to(Some(user), &record).await?;
            infolist.lazy_entry_states(section, &record, &attributes, &access).await
        })
    }

    fn versions(&self) -> Option<&dyn RecordVersions> {
        Some(self)
    }

    fn delete_model<'a>(&'a self, user: &'a R::User, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let key = record_key(record.downcast_ref::<R::Model>()?)?;
            let store = laravel::resolve::<R::Store>().await?;
            store.delete(&key, user).await
        })
    }

    fn page_heading<'a>(
        &'a self,
        user: &'a R::User,
        page: ResourcePage<'a, ErasedRecord<'a>>,
    ) -> Option<BoxFuture<'a, schema::PageHeading>> {
        let hooks = R::hooks();
        if hooks.page_heading.is_none() && hooks.record_heading.is_none() {
            return None;
        }
        Some(Box::pin(async move {
            match (page, hooks.page_heading, hooks.record_heading) {
                (ResourcePage::Index, Some(heading), _) => heading(RecordLessPage::Index, user).await,
                (ResourcePage::Create, Some(heading), _) => heading(RecordLessPage::Create, user).await,
                (ResourcePage::Edit(record), _, Some(heading)) => {
                    heading(Operation::Edit, record.downcast_ref::<R::Model>()?, user).await
                }
                (ResourcePage::View(record), _, Some(heading)) => {
                    heading(Operation::View, record.downcast_ref::<R::Model>()?, user).await
                }
                _ => Ok(schema::PageHeading::default()),
            }
        }))
    }

    fn navigation_badge<'a>(&'a self, user: &'a R::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        R::hooks().navigation_badge.map(|badge| badge(user))
    }

    // A record that the store doesn't find for the viewer may be outside their reach as well as gone, so it is hidden,
    // unless the store tells a record that is gone.
    fn activity_reach<'a>(
        &'a self,
        resource: Declared<'a, R::User>,
        user: &'a R::User,
        keys: &'a [String],
        _parent: Option<&'a dyn Resource<R::User>>,
    ) -> BoxFuture<'a, Vec<ActivityReach>> {
        Box::pin(async move {
            let store = laravel::resolve::<R::Store>().await?;
            let tells_gone = <R::Store as RecordStore<R::User>>::CAPABILITIES.contains(&Capability::Exists);
            let mut reach = Vec::with_capacity(keys.len());
            for key in keys {
                let found = store.find(key, user).await?;
                reach.push(match found {
                    Some(found) => {
                        let record = ErasedRecord::new(resource.slug(), &found);
                        if resource.reads_activity(user, &record).await? {
                            ActivityReach::Viewable {
                                route_key: self.pages.view.then(|| record_key(&found)).transpose()?,
                                pages: opened_pages(resource as &dyn Resource<R::User>, user, &record).await?,
                            }
                        } else {
                            ActivityReach::Hidden
                        }
                    }
                    None if tells_gone && !store.exists(key).await? => ActivityReach::Gone,
                    None => ActivityReach::Hidden,
                });
            }
            Ok(reach)
        })
    }

    #[cfg(feature = "dev-mcp")]
    fn find_user<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Option<R::User>> {
        R::user_by_key(key)
    }
}

impl<R: StoreResource> RecordVersions for StoreTyped<R> {
    fn version<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<String>> {
        Box::pin(async move {
            let store = laravel::resolve::<R::Store>().await?;
            Ok(store.version(record.downcast_ref::<R::Model>()?))
        })
    }
}
