use laravel::auth::Access;
use laravel::db::Connection;
use laravel::validation::{Rules, Unique};
use serde_json::{Map, Value};

use super::declaration::{StoreResource, page_url};
use super::typed::{StoreTyped, fill_form, member};
use super::{Capability, RecordStore, Stored, record_key};
use crate::RecordAbility;
use crate::form::input::FormInput;
use crate::macro_support::reading;
use crate::resource::Declared;
use crate::resource::engine::deletes::{DeleteWrite, RecordDelete, deleted_twice};
use crate::resource::engine::facts::RecordFacts;
use crate::resource::engine::list::{Listed, Page};
use crate::resource::engine::order::ShownRelated;
use crate::resource::engine::records::Records;
use crate::resource::engine::source::{ModelSource, RecordSource};
use crate::resource::engine::viewer::Viewer;
use crate::resource::engine::writes::{CreatedTranslations, EditForm, RecordSave, Saved, SavedPage};
use crate::resource::engine::{ResourceEngine, RowAnswers, VersionedActions};
use crate::resource::{Abilities, BoxFuture, ErasedRecord, Narrowing, TableQuery};
use crate::schema::BuiltinActionName;
use crate::schema::props::ColumnSummaries;
use crate::table::{Row, SortDirection, SourceQuery, TableSource, TableSpec};
use crate::trace::Trace;
use crate::version::version_text;

// How many records a walk of a store's list reads at a time.
const READ_PAGE: u64 = 100;

/// A store-backed resource as one request of its user reads it.
pub(crate) struct StoreEngine<'e, R: StoreResource> {
    pub(super) resource: Declared<'e, R::User>,
    pub(super) typed: &'e StoreTyped<R>,
    pub(super) user: Option<&'e R::User>,
    pub(super) source: StoreSource<'e, R>,
}

impl<R: StoreResource> StoreEngine<'_, R> {
    fn member(&self) -> laravel::Result<&R::User> {
        member(self.user)
    }
}

impl<R: StoreResource> ResourceEngine for StoreEngine<'_, R> {
    fn slug(&self) -> &str {
        self.resource.slug()
    }

    fn table(&self) -> &TableSpec {
        self.resource.table()
    }

    fn source(&self) -> &dyn RecordSource {
        &self.source
    }

    fn index_attributes(&self) -> Option<&[&'static str]> {
        Some(&self.typed.index_attributes)
    }

    fn title_attribute(&self) -> Option<&'static str> {
        self.resource.facts.title_attribute
    }

    fn own_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>> {
        R::hooks()
            .record_title
            .map(|title| record.downcast_ref::<R::Model>().map(title))
            .transpose()
    }

    fn translated(&self, record: &ErasedRecord<'_>, column: &str) -> laravel::Result<Option<String>> {
        self.resource.translated(record, column)
    }

    fn reported_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>> {
        self.resource.reported_title(record)
    }

    fn viewer(&self) -> &dyn Viewer {
        &self.user
    }

    fn versions(&self) -> VersionedActions {
        VersionedActions {
            record_actions: self.resource.record_actions.requires_version(),
            toolbar_actions: self.resource.toolbar_actions.versioned(),
        }
    }

    fn authorize_view_any<'a>(&'a self, trace: Trace<'a>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            self.member()?;
            self.resource.authorize_view_any(trace, self.user).await
        })
    }

    fn answers<'a>(&'a self, records: &'a Records, shows_versions: bool) -> BoxFuture<'a, Vec<RowAnswers>> {
        Box::pin(async move {
            let (resource, user) = (self.resource, self.user);
            let rows = records.of::<R::Model>()?;
            let mut answers = Vec::with_capacity(rows.len());
            for row in rows {
                let record = &ErasedRecord::new(self.slug(), row);
                let version = if shows_versions {
                    resource.edit_form().current_version(record).await?
                } else {
                    None
                };
                let answer = reading(user, row, resource.row_answers(user, record, version.as_ref())).await?;
                answers.push(RowAnswers { version, ..answer });
            }
            Ok(answers)
        })
    }

    fn edit_form(&self) -> EditForm<'_> {
        self.resource.edit_form()
    }

    fn allows<'a>(&'a self, record: &'a ErasedRecord<'a>, ability: RecordAbility) -> BoxFuture<'a, Access> {
        Box::pin(self.resource.allows(self.user, record, ability))
    }

    fn abilities<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Abilities> {
        Box::pin(self.resource.abilities(self.user, record))
    }

    fn authorize_create<'a>(&'a self, trace: Trace<'a>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let user = self.member()?;
            self.resource.authorize_create(trace, user).await
        })
    }

    fn form_locked<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<String>> {
        Box::pin(async move {
            let user = self.member()?;
            match R::hooks().form_locked {
                Some(locked) => locked(record.downcast_ref::<R::Model>()?, user).await,
                None => Ok(None),
            }
        })
    }

    fn fill_form<'a>(&'a self, record: &'a ErasedRecord<'a>, values: &'a mut Map<String, Value>) -> BoxFuture<'a, ()> {
        Box::pin(async move { fill_form::<R>(values, record.downcast_ref::<R::Model>()?, self.member()?).await })
    }

    fn rules(&self, record: Option<&ErasedRecord<'_>>) -> laravel::Result<Rules> {
        let user = self.member()?;
        let record = record.map(|record| record.downcast_ref::<R::Model>()).transpose()?;
        Ok(match &self.typed.rules {
            Some(rules) => rules(user, record),
            None => Rules::new(),
        })
    }

    // The panel refuses to boot with a unique field of a store-backed resource.
    fn unique_rule(&self, column: &str) -> Option<Unique> {
        let _ = column;
        None
    }

    // A store takes the form's values as they validated.
    fn decode(&self, form: &mut FormInput) {
        let _ = form;
    }

    fn save(&self, form: &mut FormInput, replaceable: bool) -> laravel::Result<Box<dyn RecordSave + '_>> {
        let _ = form;
        Ok(Box::new(StoreSave::<R> {
            resource: self.resource,
            slug: self.slug(),
            user: self.member()?,
            replaceable,
        }))
    }

    fn delete<'a>(
        &'a self,
        record: ErasedRecord<'static>,
        write: Option<DeleteWrite<'a>>,
    ) -> laravel::Result<Box<dyn RecordDelete + 'a>> {
        Ok(Box::new(StoreDelete::<R> {
            slug: self.slug(),
            user: self.member()?,
            write,
            record: Some(record.downcast::<R::Model>()?),
            deleted: None,
        }))
    }

    fn saved_page(&self, record: &ErasedRecord<'_>, created: bool) -> laravel::Result<SavedPage> {
        let row = record.downcast_ref::<R::Model>()?;
        let hooks = R::hooks();
        let (redirect, notification) = if created {
            (hooks.create_page_redirect, hooks.created_notification)
        } else {
            (hooks.edit_page_redirect, hooks.saved_notification)
        };
        Ok(SavedPage {
            redirect: redirect.map(|redirect| page_url::<R>(redirect(row))).transpose()?,
            notification: notification.map(|notification| notification(row)),
        })
    }
}

/// The records of a store, as one request's user reaches them.
pub(crate) struct StoreSource<'a, R: StoreResource> {
    slug: &'a str,
    record: &'a RecordFacts,
    user: Option<&'a R::User>,
}

impl<'a, R: StoreResource> StoreSource<'a, R> {
    pub(super) fn new(resource: Declared<'a, R::User>, user: Option<&'a R::User>) -> Self {
        Self {
            slug: resource.slug(),
            record: &resource.record,
            user,
        }
    }

    fn finds() -> bool {
        <R::Store as RecordStore<R::User>>::CAPABILITIES.contains(&Capability::Find)
    }

    // Walks the keys of the records that `query` selects, in the order of their keys, until `keep` stops.
    async fn each_key(
        &self,
        table: &TableSpec,
        query: &TableQuery,
        mut keep: impl FnMut(String) -> bool,
    ) -> laravel::Result<()> {
        let user = member(self.user)?;
        let key = <R::Model as Row>::KEY;
        let mut asked = SourceQuery::new(table, key, query);
        asked.sort = vec![(key, SortDirection::Asc)];
        (asked.page, asked.per_page) = (1, READ_PAGE);
        let store = laravel::resolve::<R::Store>().await?;
        loop {
            let page = store.records(&asked, user).await?;
            let read = page.rows.len() as u64;
            for row in &page.rows {
                if !keep(record_key(row)?) {
                    return Ok(());
                }
            }
            if read < asked.per_page {
                return Ok(());
            }
            asked.page += 1;
        }
    }
}

impl<R: StoreResource> RecordSource for StoreSource<'_, R> {
    fn record(&self) -> &RecordFacts {
        self.record
    }

    fn query(&self) -> Option<&ModelSource<'_>> {
        None
    }

    fn find<'a>(&'a self, key: &'a str, locked: bool) -> BoxFuture<'a, Option<ErasedRecord<'static>>> {
        // A store has no lock: its `update` compares the version itself.
        let _ = locked;
        Box::pin(async move {
            let user = member(self.user)?;
            if !Self::finds() {
                return Ok(None);
            }
            let store = laravel::resolve::<R::Store>().await?;
            let found = store.find(key, user).await?;
            Ok(found.map(|row| ErasedRecord::owned(self.slug, row)))
        })
    }

    fn find_all<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Records> {
        Box::pin(async move {
            let user = member(self.user)?;
            let mut rows: Vec<R::Model> = Vec::new();
            if Self::finds() {
                let store = laravel::resolve::<R::Store>().await?;
                for key in keys {
                    rows.extend(store.find(key, user).await?);
                }
            }
            Ok(Records::new(rows))
        })
    }

    fn list<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        query: &'a TableQuery,
        narrowing: &'a Narrowing,
    ) -> BoxFuture<'a, Listed> {
        let _ = engine;
        Box::pin(async move {
            let user = member(self.user)?;
            let mut asked = SourceQuery::new(table, <R::Model as Row>::KEY, query);
            match narrowing.limit() {
                Some(limit) => (asked.page, asked.per_page) = (1, limit),
                None => asked.per_page = narrowing.per_page(table, query.per_page),
            }
            let store = laravel::resolve::<R::Store>().await?;
            let page = store.records(&asked, user).await?;
            let (mut page_summaries, mut all_summaries) = (None, None);
            if narrowing.should_summarize() && table.has_summaries() {
                let summaries = page.summaries(table, &asked)?;
                page_summaries = summaries.page;
                all_summaries = summaries.all.filter(|_| narrowing.is_of_widget());
            }
            Ok(Listed {
                board_columns: None,
                planner_rows: None,
                record_parents: None,
                records: Records::new(page.rows),
                page: Page::Source {
                    total: page.total,
                    page: asked.page,
                    per_page: asked.per_page,
                },
                search_capped: false,
                count: None,
                groups: None,
                page_summaries,
                all_summaries,
                options: Vec::new(),
                related: ShownRelated::default(),
            })
        })
    }

    // The store's first page of the query, summed up when it holds every record that the query selects: the store
    // computes no aggregate of its own.
    fn summaries<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        query: &'a TableQuery,
    ) -> BoxFuture<'a, Option<ColumnSummaries>> {
        let _ = engine;
        Box::pin(async move {
            let user = member(self.user)?;
            let mut asked = SourceQuery::new(table, <R::Model as Row>::KEY, query);
            asked.page = 1;
            let store = laravel::resolve::<R::Store>().await?;
            let page = store.records(&asked, user).await?;
            Ok(page.summaries(table, &asked)?.all)
        })
    }

    fn keys<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        query: &'a TableQuery,
        except: &'a [String],
        limit: u64,
    ) -> BoxFuture<'a, Vec<String>> {
        let _ = engine;
        Box::pin(async move {
            let mut keys = Vec::new();
            self.each_key(table, query, |key| {
                if !except.contains(&key) {
                    keys.push(key);
                }
                (keys.len() as u64) < limit
            })
            .await?;
            Ok(keys)
        })
    }

    // The store answers one query at a time: with its total, or else with every key, counted.
    fn counts<'a>(
        &'a self,
        engine: &'a dyn ResourceEngine,
        table: &'a TableSpec,
        queries: &'a [TableQuery],
        limit: Option<u64>,
    ) -> BoxFuture<'a, Vec<u64>> {
        let _ = engine;
        Box::pin(async move {
            let user = member(self.user)?;
            let store = laravel::resolve::<R::Store>().await?;
            let mut counts = Vec::with_capacity(queries.len());
            for query in queries {
                let mut asked = SourceQuery::new(table, <R::Model as Row>::KEY, query);
                (asked.page, asked.per_page) = (1, 1);
                let count = match store.records(&asked, user).await?.total {
                    Some(total) => total,
                    None => {
                        let mut count = 0;
                        self.each_key(table, query, |_| {
                            count += 1;
                            limit.is_none_or(|limit| count <= limit)
                        })
                        .await?;
                        count
                    }
                };
                counts.push(count);
            }
            Ok(counts)
        })
    }

    // A store's write runs as it is, with no transaction.
    fn connection(&self) -> laravel::Result<Option<Connection>> {
        Ok(None)
    }
}

/// The save of one record of a store, between the resource's hooks.
struct StoreSave<'a, R: StoreResource> {
    resource: Declared<'a, R::User>,
    slug: &'a str,
    user: &'a R::User,
    replaceable: bool,
}

impl<R: StoreResource> RecordSave for StoreSave<'_, R> {
    fn mutate_before_create<'a>(&'a self, form: &'a mut FormInput) -> Option<BoxFuture<'a, ()>> {
        let mutate = R::hooks().mutate_before_create?;
        Some(Box::pin(async move {
            let mut data = form.take_data::<R::Model>();
            mutate(&mut data, self.user).await?;
            form.put_data(data);
            Ok(())
        }))
    }

    fn before_create(&self) -> Option<BoxFuture<'_, ()>> {
        R::hooks().before_create.map(|hook| hook(self.user))
    }

    fn insert<'a>(
        &'a self,
        form: FormInput,
        translations: Option<CreatedTranslations<'a>>,
    ) -> BoxFuture<'a, ErasedRecord<'static>> {
        let _ = translations;
        Box::pin(async move {
            let mut form = form;
            let data = form.take_data::<R::Model>();
            form.finish()?;
            let store = laravel::resolve::<R::Store>().await?;
            let created = store.create(data, self.user).await?;
            Ok(ErasedRecord::owned(self.slug, created))
        })
    }

    fn after_create<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ()>> {
        let hook = R::hooks().after_create?;
        Some(Box::pin(async move {
            hook(record.downcast_ref::<R::Model>()?, self.user).await
        }))
    }

    fn mutate_before_save<'a>(
        &'a self,
        form: &'a mut FormInput,
        record: &'a ErasedRecord<'a>,
    ) -> Option<BoxFuture<'a, ()>> {
        let mutate = R::hooks().mutate_before_save?;
        Some(Box::pin(async move {
            let mut data = form.take_data::<R::Model>();
            mutate(&mut data, record.downcast_ref::<R::Model>()?, self.user).await?;
            form.put_data(data);
            Ok(())
        }))
    }

    fn before_save<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ()>> {
        let hook = R::hooks().before_save?;
        Some(Box::pin(async move {
            hook(record.downcast_ref::<R::Model>()?, self.user).await
        }))
    }

    fn update<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        form: FormInput,
        version: Option<&'a Value>,
    ) -> BoxFuture<'a, Saved> {
        Box::pin(async move {
            let mut form = form;
            let data = form.take_data::<R::Model>();
            form.finish()?;
            // The list's modal saves through the `EditAction`'s `save_with`, where the resource edits in it.
            let replaced = self
                .resource
                .record_actions
                .find(BuiltinActionName::Edit.as_str())
                .ok()
                .and_then(|action| action.replaced_save())
                .filter(|_| self.replaceable && R::SIMPLE);
            if let Some(using) = replaced {
                let current = self.resource.record.copy(record)?;
                *record = using.call(current, data.into_values(), &(), self.user).await?;
                return Ok(Saved::Written);
            }
            let row = record.downcast_ref::<R::Model>()?;
            let store = laravel::resolve::<R::Store>().await?;
            // A store without versions of its own was checked against the hash of the edit record before.
            let version = version.filter(|_| store.version(row).is_some()).map(version_text);
            match store
                .update(&record_key(row)?, version.as_deref(), data, self.user)
                .await?
            {
                Stored::Saved(saved) => {
                    *record = ErasedRecord::owned(self.slug, saved);
                    Ok(Saved::Written)
                }
                Stored::Stale(theirs) => Ok(Saved::Stale(ErasedRecord::owned(self.slug, theirs))),
            }
        })
    }

    fn after_save<'a>(&'a self, record: &'a ErasedRecord<'a>) -> Option<BoxFuture<'a, ()>> {
        let hook = R::hooks().after_save?;
        Some(Box::pin(async move {
            hook(record.downcast_ref::<R::Model>()?, self.user).await
        }))
    }
}

/// The delete of one record of a store, between the resource's hooks.
struct StoreDelete<'a, R: StoreResource> {
    slug: &'a str,
    user: &'a R::User,
    write: Option<DeleteWrite<'a>>,
    record: Option<R::Model>,
    deleted: Option<R::Model>,
}

impl<R: StoreResource> RecordDelete for StoreDelete<'_, R> {
    fn record(&self) -> Option<ErasedRecord<'_>> {
        self.record.as_ref().map(|record| ErasedRecord::new(self.slug, record))
    }

    fn before_delete(&self) -> Option<BoxFuture<'_, ()>> {
        let hook = R::hooks().before_delete?;
        let record = self.record.as_ref()?;
        Some(hook(record, self.user))
    }

    fn delete(&mut self) -> BoxFuture<'_, ()> {
        let Some(record) = self.record.take() else {
            return deleted_twice(self.slug);
        };
        if R::hooks().after_delete.is_some() {
            self.deleted = Some(record.clone());
        }
        let (slug, user) = (self.slug, self.user);
        match self.write.take() {
            Some(write) => write(ErasedRecord::owned(slug, record)),
            None => Box::pin(async move {
                let store = laravel::resolve::<R::Store>().await?;
                store.delete(&record_key(&record)?, user).await
            }),
        }
    }

    fn after_delete(&self) -> Option<BoxFuture<'_, ()>> {
        let hook = R::hooks().after_delete?;
        let record = self.deleted.as_ref()?;
        Some(hook(record, self.user))
    }
}
