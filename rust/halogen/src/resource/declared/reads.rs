use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::pagination::Paginator;
use serde_json::{Map, Value};

use super::{DeclaredResource, ResourceReads};
use crate::form::item_passwords::leave_item_passwords_out;
use crate::form::{Field, FieldAccess, OPTIONS_LIMIT, RelatedKey, ViewableFiles, holds_private_files};
use crate::macro_support::table_for;
use crate::resource::engine::aggregates::{Aggregated, Aggregation, aggregate};
use crate::resource::engine::children::{ChildFact, Untrashed};
use crate::resource::engine::finders::{
    find_key, page_links, peek_links, record_links, related_options, tree_takes, viewable_links, viewable_records,
};
use crate::resource::engine::list::{expansion, index, matching_keys, summaries, tab_counts, unread_filters};
use crate::resource::engine::options::{can_choose, missing_keys, record_options, record_options_for, reported_titles};
use crate::resource::engine::record_navigation::record_navigation;
use crate::resource::{
    BoxFuture, ErasedRecord, FormRecord, IndexRecords, Narrowing, PageReader, RecordAbility, RecordOptions,
    ResourceAuthorization as _, ResourceSchema as _, Seen, TableQuery, ViewedRecords, changed_values,
};
use crate::schema::props::{ColumnSummaries, RecordNavigation};
use crate::schema::{self, Operation};
use crate::table::tree::Tree;
use crate::{PanelUser, RecordLink, Resource};

impl<U: PanelUser> DeclaredResource<'_, U> {
    fn seen(&self, record: FormRecord, access: Option<Arc<FieldAccess>>) -> laravel::Result<Seen<PageReader>> {
        let mut seen = Seen::page(record, access);
        // From what the page still holds, so a title that the user may not see stays out.
        if let Some(title) = self.title_in(seen.values(), seen.record())? {
            seen.set_title(title);
        }
        Ok(seen)
    }

    // The record's own files show by its own `view`, and each related record's by that of its resource, which this asks
    // once for each, or as its parent's where the panel has none. A repeater of related records with private files loads them once more.
    async fn viewable_files(
        &self,
        user: Option<&U>,
        seen: &Seen<PageReader>,
    ) -> laravel::Result<Option<ViewableFiles>> {
        let edit = self.edit_form();
        let fields: Vec<&Field> = edit.form.fields().filter(|field| holds_private_files(field)).collect();
        if seen.infolist().is_some() || edit.writes.children.is_empty() || fields.is_empty() {
            return Ok(None);
        }
        let panel = crate::panel::current::<U>().await?;
        let mut related = RelatedFiles {
            user,
            resources: panel.related_resources(self),
            untrashed: edit.untrashed,
            viewable: BTreeMap::new(),
        };
        let can_view = seen.can_view();
        related
            .read(seen.record(), None, can_view, &edit.writes.children, fields)
            .await?;
        Ok(Some(ViewableFiles::new(seen.can_view(), related.viewable)))
    }

    // Whether `user` may drag the records of the list's tree.
    async fn moves_in_tree(&self, user: &U) -> laravel::Result<bool> {
        if !self.table().has_tree() {
            return Ok(false);
        }
        let table = table_for(self.table(), Some(user)).await?;
        Ok(table.is_reorderable() && !table.is_read_only() && self.can_reorder(user).await?)
    }

    // An entry may show a list of the form's, whose items' passwords no page receives.
    fn hide_item_passwords(&self, record: &mut Value) {
        if let Value::Object(values) = record {
            leave_item_passwords_out(self.parts.form.fields(), values);
        }
    }
}

struct RelatedFiles<'a, U> {
    user: Option<&'a U>,
    resources: Vec<(&'a str, &'a dyn Resource<U>)>,
    untrashed: Untrashed,
    viewable: BTreeMap<RelatedKey, bool>,
}

impl<U: PanelUser> RelatedFiles<'_, U> {
    fn read<'r>(
        &'r mut self,
        record: &'r ErasedRecord<'r>,
        around: Option<&'r RelatedKey>,
        shows: bool,
        children: &'r [ChildFact],
        fields: Vec<&'r Field>,
    ) -> BoxFuture<'r, ()> {
        Box::pin(async move {
            for field in fields {
                let (Some(items), Some(child)) = (
                    field.items(),
                    children.iter().find(|child| child.name() == field.name()),
                ) else {
                    continue;
                };
                let Some(has_many) = items.has_many() else { continue };
                let kinds = items.kinds();
                let nested: Vec<&Field> = kinds
                    .iter()
                    .flat_map(|kind| kind.form.fields())
                    .filter(|field| holds_private_files(field))
                    .collect();
                let resource = self.resources.iter().find(|(path, _)| *path == child.path());
                let resource = resource.map(|(_, resource)| *resource);
                for (key, related) in child.keyed(record, has_many, self.untrashed).await? {
                    let can_view = match resource {
                        Some(resource) => resource.authorization().can_view(self.user, &related).await?,
                        None => shows,
                    };
                    let key = RelatedKey::new(around, field.name(), has_many, key);
                    self.read(&related, Some(&key), can_view, child.nested_children(), nested.clone())
                        .await?;
                    self.viewable.insert(key, can_view);
                }
            }
            Ok(())
        })
    }
}

impl<U: PanelUser> ResourceReads<U> for DeclaredResource<'_, U> {
    fn route_key_of<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Option<String>> {
        if self.parts.model.is_none() {
            return Box::pin(async { Ok(None) });
        }
        crate::resource::engine::finders::route_key_by_key(self.engine(Some(user)), key)
    }

    fn index<'a>(
        &'a self,
        user: Option<&'a U>,
        query: TableQuery,
        narrowing: Narrowing,
    ) -> BoxFuture<'a, IndexRecords> {
        Box::pin(async move {
            let narrowing = match user {
                Some(user) if narrowing.is_of_page() && self.moves_in_tree(user).await? => narrowing.moving_in_tree(),
                _ => narrowing,
            };
            let engine = if narrowing.names_no_parent() {
                self.relating_engine(user)
            } else {
                self.engine(user)
            };
            let mut index = index(engine, query, narrowing).await?;
            self.add_to_index(user, &mut index).await?;
            self.link_to_pages(&mut index)?;
            Ok(index)
        })
    }

    fn tab_counts<'a>(
        &'a self,
        user: Option<&'a U>,
        tabs: Vec<String>,
    ) -> BoxFuture<'a, Option<BTreeMap<String, u64>>> {
        tab_counts(self.engine(user), tabs)
    }

    fn summaries<'a>(
        &'a self,
        user: Option<&'a U>,
        query: TableQuery,
        withheld: Vec<&'static str>,
    ) -> BoxFuture<'a, Option<ColumnSummaries>> {
        summaries(self.engine(user), query, withheld)
    }

    fn aggregate<'a>(
        &'a self,
        user: &'a U,
        query: TableQuery,
        aggregation: Aggregation,
        withheld: Vec<&'static str>,
    ) -> BoxFuture<'a, Aggregated> {
        aggregate(self.engine(Some(user)), query, aggregation, withheld)
    }

    fn matching_keys<'a>(
        &'a self,
        user: &'a U,
        query: TableQuery,
        except: Vec<String>,
        limit: u64,
    ) -> BoxFuture<'a, Vec<String>> {
        matching_keys(self.engine(Some(user)), query, except, limit)
    }

    fn unread_filters<'a>(&'a self, user: &'a U, query: &'a TableQuery) -> BoxFuture<'a, Vec<String>> {
        unread_filters(self.engine(Some(user)), query)
    }

    fn record_navigation<'a>(
        &'a self,
        user: Option<&'a U>,
        key: Value,
        query: TableQuery,
        operation: Operation,
    ) -> BoxFuture<'a, RecordNavigation> {
        Box::pin(async move {
            // A policy without `view` opens the View page to whom its `update` allows.
            let ability = if operation == Operation::View && self.policy()?.declares_view {
                RecordAbility::View
            } else {
                RecordAbility::Update
            };
            record_navigation(self.engine(user), key, query, ability).await
        })
    }

    fn view_record<'a>(
        &'a self,
        user: Option<&'a U>,
        key: &'a str,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Seen<PageReader>> {
        Box::pin(async move {
            let mut record = self.typed.view_record(self, user, key, related).await?;
            self.hide_item_passwords(&mut record.record);
            if let Some(user) = user {
                self.add_to_record_header(user, &mut record).await?;
            }
            // The page shows the infolist, or else the form, which the record's own holds where it has one.
            let access = match (user, record.infolist.is_some() || record.locked_form.is_some()) {
                (_, true) => None,
                (Some(user), false) => Some(self.form_access(user).await?),
                (None, false) => Some(Arc::new(self.guest_form_access().await?)),
            };
            let mut seen = self.seen(record, access)?;
            if let Some(files) = self.viewable_files(user, &seen).await? {
                seen.set_files(files);
            }
            Ok(seen)
        })
    }

    fn viewed_records<'a>(
        &'a self,
        user: &'a U,
        keys: &'a [String],
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, Option<ViewedRecords>> {
        if self.related_resource().is_some() {
            return Box::pin(async { Err(laravel::abort(404)) });
        }
        Box::pin(async move {
            let (records, is_complete) = match self.typed.viewed_records(self, user, keys, related).await {
                Ok(viewed) => viewed,
                // Such as a required relation whose record is gone, which fails the View page alone.
                Err(error) => {
                    let resource = self.slug();
                    tracing::warn!(resource, %error, "a record can't load what its View page shows");
                    return Ok(None);
                }
            };
            let records = records
                .into_iter()
                .map(|record| Ok((self.record.route_key_of(&record)?, record)));
            Ok(Some(ViewedRecords {
                records: records.collect::<laravel::Result<_>>()?,
                is_complete,
            }))
        })
    }

    fn edit_record<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, Seen<PageReader>> {
        Box::pin(async move {
            let mut record = self.typed.edit_record(self, user, key).await?;
            self.hide_item_passwords(&mut record.record);
            self.add_to_record_header(user, &mut record).await?;
            let access = match record.locked_form {
                Some(_) => None,
                None => Some(self.form_access(user).await?),
            };
            let mut seen = self.seen(record, access)?;
            if let Some(files) = self.viewable_files(Some(user), &seen).await? {
                seen.set_files(files);
            }
            Ok(seen)
        })
    }

    fn lazy_entries<'a>(
        &'a self,
        user: Option<&'a U>,
        key: &'a str,
        section: &'a str,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, schema::EntryStates> {
        Box::pin(async move {
            let mut states = self.typed.lazy_entries(self, user, key, section, related).await?;
            leave_item_passwords_out(self.parts.form.fields(), &mut states.values);
            Ok(states)
        })
    }

    fn expansion<'a>(&'a self, user: Option<&'a U>, key: &'a str) -> BoxFuture<'a, Option<schema::EntryStates>> {
        Box::pin(async move {
            let mut states = expansion(self.engine(user), key).await?;
            if let Some(states) = &mut states {
                leave_item_passwords_out(self.parts.form.fields(), &mut states.values);
            }
            Ok(states)
        })
    }

    fn record_version<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<Value>> {
        if self.related_resource().is_some() {
            return Box::pin(async { Ok(None) });
        }
        Box::pin(async move { self.edit_form().current_version(record).await })
    }

    fn page_version<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<Value>> {
        if self.related_resource().is_some() {
            return Box::pin(async { Ok(None) });
        }
        Box::pin(async move { self.edit_form().page_version(record).await })
    }

    fn changed_by_fill<'a>(
        &'a self,
        record: &'a ErasedRecord<'a>,
        shown: &'a Map<String, Value>,
    ) -> BoxFuture<'a, Vec<String>> {
        Box::pin(async move {
            let edit = self.edit_form();
            if !edit.writes.has_fill {
                return Ok(Vec::new());
            }
            Ok(changed_values(shown, &edit.page_record(record).await?))
        })
    }

    fn record_attributes(&self, record: &ErasedRecord<'_>, names: &[&str]) -> laravel::Result<Map<String, Value>> {
        if self.related_resource().is_some() {
            return Ok(Map::new());
        }
        let mut attributes = match self.parts.record.json(record)? {
            Value::Object(attributes) => attributes,
            _ => Map::new(),
        };
        attributes.retain(|name, _| names.contains(&name.as_str()));
        Ok(attributes)
    }

    fn find_key<'a>(&'a self, user: &'a U, column: &'a str, value: Value) -> BoxFuture<'a, Option<Value>> {
        if self.parts.model.is_none() {
            return Box::pin(async { Ok(None) });
        }
        find_key(self.relating_engine(Some(user)), column, value)
    }

    fn existing_keys<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, Vec<String>> {
        self.typed.existing_keys(keys)
    }

    fn relationship_filter_options(&self, relation: &str) -> Option<RecordOptions> {
        self.table().relationship_options(relation, OPTIONS_LIMIT)
    }

    fn filter_search_results<'a>(
        &'a self,
        filter: &'a str,
        search: &'a str,
        values: Vec<String>,
    ) -> BoxFuture<'a, Option<Vec<schema::SelectOption>>> {
        Box::pin(self.table().filter_search_results(filter, search, values))
    }

    fn relationship_column_options(&self, column: &str) -> Option<RecordOptions> {
        self.table().relationship_column_options(column)
    }

    fn related_options<'a>(
        &'a self,
        user: &'a U,
        field: &'a str,
        record: Option<&'a str>,
    ) -> BoxFuture<'a, Option<schema::CheckboxListOptions>> {
        if self.parts.model.is_none() {
            return Box::pin(async { Ok(None) });
        }
        related_options(self.engine(Some(user)), field, record)
    }

    fn record_options<'a>(
        &'a self,
        user: &'a U,
        options: &'a RecordOptions,
    ) -> BoxFuture<'a, Paginator<schema::SelectOption>> {
        // A store's records are no model's related records, so they are no relationship's options.
        if self.parts.model.is_none() {
            let page = Paginator::new(Vec::new(), 0, options.limit(), options.page());
            return Box::pin(async move { Ok(page) });
        }
        record_options(self.relating_engine(Some(user)), options)
    }

    fn record_options_for<'a>(
        &'a self,
        user: Option<&'a U>,
        options: &'a RecordOptions,
        keys: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<schema::SelectOption>>> {
        if self.parts.model.is_none() {
            return Box::pin(async move { Ok(vec![None; keys.len()]) });
        }
        record_options_for(self.relating_engine(user), options, keys)
    }

    fn reported_titles<'a>(&'a self, user: &'a U, keys: &'a [Value]) -> BoxFuture<'a, Vec<schema::SelectOption>> {
        if self.parts.model.is_none() {
            return Box::pin(async { Ok(Vec::new()) });
        }
        reported_titles(self.relating_engine(Some(user)), keys)
    }

    fn missing_keys<'a>(&'a self, keys: &'a [Value]) -> BoxFuture<'a, Vec<String>> {
        if self.parts.model.is_none() {
            return Box::pin(async { Ok(Vec::new()) });
        }
        missing_keys(self.engine(None), keys)
    }

    fn can_choose<'a>(&'a self, user: &'a U, options: &'a RecordOptions, keys: &'a [String]) -> BoxFuture<'a, bool> {
        if self.parts.model.is_none() {
            return Box::pin(async { Ok(false) });
        }
        can_choose(self.relating_engine(Some(user)), options, keys)
    }

    fn record_links<'a>(&'a self, user: &'a U, keys: &'a [Value]) -> BoxFuture<'a, Vec<Option<String>>> {
        if self.parts.model.is_none() {
            return Box::pin(async move { Ok(vec![None; keys.len()]) });
        }
        record_links::<U>(self.engine(Some(user)), &self.parts.facts, keys)
    }

    fn viewable_links<'a>(&'a self, user: &'a U, keys: &'a [Value]) -> BoxFuture<'a, Vec<Option<RecordLink>>> {
        if self.parts.model.is_none() {
            return Box::pin(async move { Ok(vec![None; keys.len()]) });
        }
        Box::pin(async move {
            let declares_view = self.policy()?.declares_view;
            let model_label = self.parts.labels.model_label.text();
            viewable_links::<U>(
                self.engine(Some(user)),
                declares_view,
                &self.parts.facts,
                model_label,
                keys,
            )
            .await
        })
    }

    fn page_links<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, Vec<Option<String>>> {
        page_links::<U>(self.engine(Some(user)), &self.parts.facts, keys)
    }

    fn peek_links<'a>(&'a self, user: &'a U, keys: &'a [Value]) -> BoxFuture<'a, Vec<Option<String>>> {
        if self.parts.model.is_none() || !self.parts.facts.record_pages.view {
            return Box::pin(async move { Ok(vec![None; keys.len()]) });
        }
        Box::pin(async move {
            let declares_view = self.policy()?.declares_view;
            peek_links::<U>(self.engine(Some(user)), declares_view, keys).await
        })
    }

    fn viewable_records<'a>(
        &'a self,
        user: &'a U,
        keys: &'a [Value],
    ) -> BoxFuture<'a, Vec<Option<ErasedRecord<'static>>>> {
        if self.parts.model.is_none() {
            return Box::pin(async move { Ok(keys.iter().map(|_| None).collect()) });
        }
        Box::pin(async move {
            let declares_view = self.policy()?.declares_view;
            viewable_records(self.engine(Some(user)), declares_view, keys).await
        })
    }

    fn tree_takes<'a>(
        &'a self,
        parent: &'static str,
        record: Option<&'a str>,
        above: &'a Value,
    ) -> BoxFuture<'a, bool> {
        if self.parts.model.is_none() {
            return Box::pin(async { Ok(true) });
        }
        let tree = Tree {
            parent,
            max_depth: self.table().max_depth_of(parent),
        };
        Box::pin(async move { tree_takes(&*self.engine(None), tree, record, above).await })
    }
}
