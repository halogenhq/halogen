use std::any::TypeId;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::{iter, ptr};

use schemars::Schema;
use serde_json::{Map, Value};

use super::{DeclaredResource, ResourceParts, ResourceSchema};
use crate::action::ModalAccess;
use crate::broadcast::LiveEvent;
use crate::console::doctor::Inspection;
use crate::entries::infolist::InfolistSpec;
use crate::form::{Field, FieldAccess, FormSpec, json_schema, save_buttons_problem};
use crate::macro_support::{
    FormActionEntry, create_access, field_access, fill_access, form_access, form_for, record_form_access,
    resource_table, table_for,
};
use crate::model_database::lacks_unaccent;
use crate::model_type::ModelType;
use crate::panel::AbilityList;
use crate::records::{ExposedActions, ExposedSchema, exposed_schema};
use crate::relation_manager::RelationManager;
use crate::resource::engine::model::ModelFacts;
use crate::resource::engine::options::offer_related;
use crate::resource::engine::relations::{RelatedPeek, related_links, related_peeks};
use crate::resource::{
    BoxFuture, ErasedRecord, Exposure, LensSpec, PageHeader, PageHeaders, RecordLessPage, ResourceAbility,
    ResourceAuthorization, SchemaAnswer, TableActions, TableActionsAccess, TableAnswer, TableQuery, index_attributes,
};
use crate::schema::{self, BuiltinActionName};
use crate::site::{Site, place};
use crate::table::SearchMode;
use crate::table::board::BoardSpec;
use crate::table::columns::image_column::ListedImages;
use crate::table::spec::TableSpec;
use crate::widgets::WidgetConfiguration;
use crate::{PanelUser, Resource};

impl<U: PanelUser> DeclaredResource<'_, U> {
    // Whether a page or the toolbar holds the built-in action that opens the dialog. A relation manager's header
    // always holds its own.
    fn places(&self, action: BuiltinActionName) -> bool {
        let parts = &self.parts;
        self.related_resource().is_some()
            || parts.toolbar_actions.has_builtin(action)
            || [
                &parts.index_actions,
                &parts.create_actions,
                &parts.edit_actions,
                &parts.view_actions,
            ]
            .into_iter()
            .any(|actions| actions.has_builtin(action))
    }

    // A related record that goes to the trash is undone from its toast (D40), which the manager's own type can't tell.
    fn without_undone_confirmations(&self, table: &mut schema::Table) {
        let related = self.related_resource().and_then(|related| related.writes());
        if !related.is_some_and(|writes| writes.has_soft_deletes()) {
            return;
        }
        let items = table.record_actions.iter_mut().chain(&mut table.toolbar_actions);
        for action in items.flat_map(schema::ActionItem::actions_mut) {
            if action.name == BuiltinActionName::Delete.as_str() {
                action.requires_confirmation = false;
                action.modal_width = action.default_modal_width();
            }
        }
    }

    // What the dialog of the export or the import asks of the user, or none for one who may not run it.
    async fn transfer_access(
        &self,
        ability: ResourceAbility,
        user: Option<&U>,
    ) -> laravel::Result<Option<ModalAccess>> {
        let (action, declared) = match ability {
            ResourceAbility::Import => (BuiltinActionName::Import, self.parts.import.is_some()),
            _ => (BuiltinActionName::Export, self.parts.export.is_some()),
        };
        match user {
            Some(user) if declared && self.places(action) && self.can(user, ability).await? => {
                ModalAccess::of(self.parts.options_form(action), user).await.map(Some)
            }
            _ => Ok(None),
        }
    }
}

impl<U> ResourceParts<U> {
    /// The parts, each of whose problems has the line in front of it that a host would change.
    pub fn placed(mut self) -> Self {
        place(&mut self.problems, self.site);
        self
    }
}

impl<U: PanelUser> ResourceParts<U> {
    // The resource's own, then its lenses'.
    fn tables(&self) -> impl Iterator<Item = &TableSpec> {
        iter::once(&self.table).chain(self.lenses.iter().map(LensSpec::table))
    }

    /// The resource's schema with every field, column and action, which its revision hashes.
    pub fn declared_schema(&self) -> schema::Resource {
        self.declared_schema_of(&self.table)
    }

    // With `table`, the resource's own or a lens's, as its list's.
    fn declared_schema_of(&self, table: &TableSpec) -> schema::Resource {
        schema::Resource {
            form: self.form.to_schema(),
            infolist: self.infolist.as_ref().map(InfolistSpec::to_schema),
            table: schema::Table {
                record_actions: self.record_actions.to_schema(),
                toolbar_actions: self.toolbar_actions.to_schema(),
                ..self.table_schema(table)
            },
            ..self.settings()
        }
    }

    /// What keeps `resource` from showing a column of its list or of a lens: an attribute of the model
    /// `model` that isn't one of `keys`, those that it reads of a row.
    pub fn unread_columns(&self, resource: &str, model: &str, keys: &[&str]) -> Vec<String> {
        let unread = |table: &TableSpec| {
            // A computed column's value, a trend's, and a relation manager's join row's, isn't an attribute.
            let is_attribute = |name: &str| {
                !table.iter_columns().any(|column| {
                    let is_apart = column.is_computed() || column.is_trend() || column.join_row_type().is_some();
                    is_apart && column.name() == name
                })
            };
            let mut names = index_attributes(&self.declared_schema_of(table));
            names.retain(|name| !keys.contains(&name.as_str()) && is_attribute(name));
            names
        };
        let own = unread(&self.table).into_iter().map(|name| {
            format!(
                "{resource} can't show `{name}` on the list page: write its column as `{model}::{name}` in `table()`"
            )
        });
        let lenses = self.lenses.iter().flat_map(|lens| {
            let owner = lens.owner(resource);
            unread(lens.table()).into_iter().map(move |name| {
                format!("{owner} can't show `{name}`: write its column as `{model}::{name}` in `lenses()`")
            })
        });
        own.chain(lenses).collect()
    }

    fn table_schema(&self, table: &TableSpec) -> schema::Table {
        schema::Table {
            importer: self.import.as_ref().map(|import| import.to_schema(&self.form)),
            exporter: self.export.as_ref().map(|export| export.to_schema(table)),
            ..resource_table(table, self.facts.title_attribute)
        }
    }

    fn settings(&self) -> schema::Resource {
        schema::Resource {
            v: schema::Version,
            slug: self.labels.slug.clone(),
            model_label: self.labels.model_label.text(),
            plural_model_label: self.labels.plural_model_label.text(),
            navigation_label: self.labels.navigation_label.text(),
            record_route_key_name: self.record.route_key.into(),
            record_title_attribute: self.facts.title_attribute.map(String::from),
            max_content_width: self.facts.max_content_width,
            form_actions_are_sticky: self.facts.form_actions_are_sticky,
            without_record_navigation: self.facts.without_record_navigation,
            autosave: self.facts.autosave,
            ..schema::Resource::default()
        }
    }
}

impl<U: PanelUser> ResourceSchema<U> for DeclaredResource<'_, U> {
    fn problems(&self) -> &[String] {
        &self.parts.problems
    }

    fn site(&self) -> Site {
        self.parts.site
    }

    fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        self.parts.list_abilities(list);
        self.added_abilities(list);
    }

    fn doctor<'a>(&'a self) -> Option<BoxFuture<'a, Inspection>> {
        self.typed.doctor(self)
    }

    fn holds_rows(&self, rows: u64) -> BoxFuture<'_, bool> {
        Box::pin(async move {
            match self.parts.model {
                Some(model) => model.holds_rows(rows).await,
                None => Ok(false),
            }
        })
    }

    fn lacks_unaccent(&self) -> BoxFuture<'_, bool> {
        let table = &self.parts.table;
        // An engine searches nothing in the database, and the application's own function folds the text of a trigram
        // index.
        let is_called = !matches!(table.matching_search_mode(), SearchMode::Engine | SearchMode::Trigram)
            && table
                .searchable_columns()
                .into_iter()
                .any(|name| table.is_search_folded(name));
        Box::pin(async move {
            match self.parts.model {
                Some(model) if is_called => lacks_unaccent(&model.connection()?).await,
                _ => Ok(false),
            }
        })
    }

    fn relationships(&self) -> Vec<(&'static str, ModelType)> {
        self.parts.facts.relationships.clone()
    }

    fn extra_inputs(&self) -> Vec<&'static str> {
        self.parts
            .form
            .fields()
            .filter(|field| field.is_extra_input())
            .map(Field::name)
            .collect()
    }

    fn entry_relations(&self) -> Vec<(&'static str, ModelType)> {
        self.parts.facts.entry_relations.clone()
    }

    fn foreign_keys(&self) -> Vec<(&'static str, &'static str)> {
        self.parts.model.map_or_else(Vec::new, ModelFacts::foreign_keys)
    }

    fn related_links(&self) -> Vec<(&'static str, ModelType)> {
        match self.parts.model {
            Some(model) => related_links(self.table(), model),
            None => Vec::new(),
        }
    }

    fn peeks(&self) -> Vec<RelatedPeek<'_>> {
        let Some(model) = self.parts.model else {
            return Vec::new();
        };
        let relations = &self.parts.facts.entry_relations;
        // A lens shows its own table, and the resource's infolist.
        let infolist = self.parts.infolist.iter().filter(|_| self.shown_lens().is_none());
        let entries = infolist
            .flat_map(InfolistSpec::peeks)
            .filter_map(|(shown, relation, peek)| {
                let (_, model) = relations.iter().find(|(name, _)| *name == relation)?;
                Some(RelatedPeek {
                    name: shown.entry.base().name(),
                    relates_one: peek.relates_one,
                    model: *model,
                    peek: &peek.spec,
                })
            });
        let mut peeks = related_peeks(self.table(), model);
        peeks.extend(entries);
        peeks
    }

    fn declared(&self) -> schema::Resource {
        let mut declared = schema::Resource {
            slug: self.slug().to_owned(),
            lens: self.shown_lens().map(|lens| lens.name().to_owned()),
            breadcrumbs: self.breadcrumbs(),
            open_to_ai: self.ai_access().reads,
            ..self.parts.declared_schema_of(self.table())
        };
        self.without_undone_confirmations(&mut declared.table);
        self.add_to_declared(&mut declared);
        declared
    }

    fn has_version_check(&self) -> bool {
        self.parts.writes.version_check
    }

    fn attribute_schema(&self, name: &str) -> Option<Schema> {
        let mut columns = self.table().iter_columns();
        let entries = self.parts.infolist.iter().flat_map(InfolistSpec::all_entries);
        let is_computed = columns.any(|column| column.name() == name && column.is_computed())
            || entries.into_iter().any(|shown| shown.entry.computes(name));
        if is_computed {
            return None;
        }
        match self.parts.model {
            Some(model) => model.attribute_schema(name),
            // A store's columns hold what its rows serialize, whose types it doesn't name.
            None => Some(json_schema::any()),
        }
    }

    fn images(&self) -> Vec<ListedImages<'_>> {
        let columns = self.table().iter_columns();
        let images = columns.filter_map(|column| {
            let of_model = self.parts.model.is_none_or(|model| model.has_column(column.name()));
            Some(ListedImages {
                name: column.name(),
                storage: column.storage()?,
                is_own: of_model && !column.is_computed(),
            })
        });
        images.collect()
    }

    fn formats_state(&self, name: &str) -> bool {
        let mut fields = self.parts.form.fields();
        fields.any(|field| field.name() == name && field.formats_state())
    }

    fn infolist(&self) -> Option<&InfolistSpec> {
        self.parts.infolist.as_ref()
    }

    fn translatable_names(&self) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = Vec::new();
        for table in self.parts.tables() {
            names.extend(table.translatable_column_names());
            names.extend(
                table
                    .expansion()
                    .into_iter()
                    .flat_map(InfolistSpec::translatable_entries),
            );
        }
        names.extend(self.infolist().into_iter().flat_map(InfolistSpec::translatable_entries));
        names.sort_unstable();
        names.dedup();
        names
    }

    fn related_cursor_sorts(&self) -> Vec<(&'static str, TypeId, &'static str)> {
        let Some(model) = self.parts.model else {
            return Vec::new();
        };
        let tables = self.parts.tables().filter(|table| table.pagination_mode().is_cursor());
        let names: BTreeSet<_> = tables
            .flat_map(|table| {
                let sorted = table.sortable_columns().into_iter();
                let sorted = sorted.flat_map(|sort| table.sort_columns(sort).unwrap_or_default());
                sorted.chain(table.group_columns().into_iter().map(|(column, _)| column))
            })
            .collect();
        // The table's own checks refuse a column that may hold NULL.
        names
            .into_iter()
            .filter(|name| !model.is_nullable(name))
            .filter_map(|name| {
                let (_, relation, column) = model.related_column(name)?;
                Some((name, relation.related.into(), column.name()))
            })
            .collect()
    }

    fn searched_related_translations(&self) -> Vec<(String, TypeId, &'static str)> {
        let Some(model) = self.parts.model else {
            return Vec::new();
        };
        let names: Vec<&str> = self
            .parts
            .tables()
            .flat_map(TableSpec::declared_search_columns)
            .collect();
        model.searched_translations(&names)
    }

    fn expansion(&self) -> Option<&InfolistSpec> {
        self.table().expansion()
    }

    fn other_tables(&self) -> Vec<&TableSpec> {
        let mut tables = self.tables();
        tables.retain(|table| !ptr::eq(*table, self.table()));
        tables
    }

    fn revision(&self) -> laravel::Result<Arc<str>> {
        self.revisions().current(|| {
            let every_column = self.table().for_access(&Default::default());
            (
                self.parts.declared_schema_of(self.table()),
                self.parts.table_schema(&every_column),
            )
        })
    }

    fn table_answer<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, TableAnswer> {
        Box::pin(async move {
            let table = table_for(self.table(), user).await?;
            let reorderable = match user {
                Some(user) if table.is_reorderable() && !table.is_read_only() => self.can_reorder(user).await?,
                _ => false,
            };
            let mut answer = TableAnswer {
                access: table.seen().clone(),
                reorderable,
                export_options: self.transfer_access(ResourceAbility::Export, user).await?,
                import_options: self.transfer_access(ResourceAbility::Import, user).await?,
                ..TableAnswer::default()
            };
            self.add_to_table_answer(&mut answer);
            Ok(answer)
        })
    }

    fn schema_answer<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, SchemaAnswer> {
        Box::pin(async move {
            let actions = match user {
                Some(user) => Some(TableActionsAccess {
                    record_actions: self.parts.record_actions.access(user).await?,
                    toolbar_actions: self.parts.toolbar_actions.access(user).await?,
                }),
                None => None,
            };
            let mut answer = SchemaAnswer {
                slug: self.slug().to_owned(),
                lens: self.shown_lens().map(|lens| lens.name().to_owned()),
                breadcrumbs: self.breadcrumbs(),
                open_to_ai: self.ai_access().reads,
                table: self.table_answer(user).await?,
                actions,
                infolist: match &self.parts.infolist {
                    Some(infolist) => infolist.access(user).await?,
                    None => Default::default(),
                },
                ..SchemaAnswer::default()
            };
            self.add_to_schema_answer(user, &mut answer).await?;
            Ok(answer)
        })
    }

    fn table_schema_for(&self, answer: &TableAnswer) -> schema::Table {
        let seen = self.table().for_access(&answer.access);
        let mut table = self.parts.table_schema(&seen);
        table.reorderable &= answer.reorderable;
        let shown = |action, access: &ModalAccess| access.shown(self.parts.options_form(action));
        table.exporter = table
            .exporter
            .zip(answer.export_options.as_ref())
            .map(|(exporter, access)| {
                let (options, option_labels) = shown(BuiltinActionName::Export, access);
                schema::Exporter {
                    options,
                    option_labels,
                    ..exporter
                }
            });
        table.importer = table
            .importer
            .zip(answer.import_options.as_ref())
            .map(|(importer, access)| {
                let (options, option_labels) = shown(BuiltinActionName::Import, access);
                schema::Importer {
                    options,
                    option_labels,
                    ..importer
                }
            });
        for filter in &self.parts.facts.relation_filters {
            seen.fill_relationship_options(&mut table, filter, Vec::new());
        }
        table.columns.extend(answer.added_columns.iter().cloned());
        table
    }

    fn unread_filters(&self, answer: &TableAnswer, query: &TableQuery) -> Vec<String> {
        self.table().for_access(&answer.access).unread_filters(query)
    }

    fn filter_models(&self) -> Vec<(&'static str, ModelType)> {
        self.table().filter_models()
    }

    fn schema_for(&self, answer: &SchemaAnswer) -> schema::Resource {
        let mut table = self.table_schema_for(&answer.table);
        if let Some(actions) = &answer.actions {
            table.record_actions = self.parts.record_actions.to_schema_for(&actions.record_actions);
            table.toolbar_actions = self.parts.toolbar_actions.to_schema_for(&actions.toolbar_actions);
        }
        let added = &answer.added_actions;
        table.record_actions.extend(added.record_actions.iter().cloned());
        table.toolbar_actions.extend(added.toolbar_actions.iter().cloned());
        self.without_undone_confirmations(&mut table);
        schema::Resource {
            slug: answer.slug.clone(),
            lens: answer.lens.clone(),
            breadcrumbs: answer.breadcrumbs.clone(),
            open_to_ai: answer.open_to_ai,
            infolist: self
                .parts
                .infolist
                .as_ref()
                .map(|infolist| infolist.to_schema_for(&answer.infolist)),
            table,
            ..self.parts.settings()
        }
    }

    fn loads_filter_options(&self) -> bool {
        self.table().loads_filter_options()
    }

    fn filter_forms(&self) -> Vec<(&str, &FormSpec)> {
        self.table().filter_forms()
    }

    fn offer_related<'a>(
        &'a self,
        user: Option<&'a U>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        table: &'a mut schema::Table,
    ) -> BoxFuture<'a, ()> {
        let filters = &self.parts.facts.relation_filters;
        if filters.is_empty() && !self.table().loads_filter_options() {
            return Box::pin(async { Ok(()) });
        }
        offer_related(self.table(), filters, user, related, table)
    }

    fn form_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Arc<FieldAccess>> {
        Box::pin(form_access(&self.parts.form, user))
    }

    fn field_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Arc<FieldAccess>> {
        Box::pin(field_access(&self.parts.form, user))
    }

    fn record_form_access<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, FieldAccess> {
        Box::pin(async move { record_form_access(self, &self.edit_form(), user, record).await })
    }

    fn guest_form_access(&self) -> BoxFuture<'_, FieldAccess> {
        Box::pin(async move {
            let mut access = self.parts.form.guest_access().await?;
            let panel = crate::panel::current::<U>().await?;
            for layout in self.parts.form.fields().filter(|field| field.edits_related_record()) {
                if panel.related(None, self, layout.name()).await?.is_none() {
                    access.hide(layout.name());
                }
            }
            Ok(access)
        })
    }

    fn create_form_access<'a>(&'a self, user: &'a U, fill: Map<String, Value>) -> BoxFuture<'a, FieldAccess> {
        Box::pin(async move {
            let access = fill_access(&self.parts.form, user, fill, self.parts.facts.decode).await?;
            create_access(self, &self.edit_form(), user, access).await
        })
    }

    fn form_schema_for(&self, access: &FieldAccess) -> schema::Form {
        self.parts.form.to_schema_for(access)
    }

    fn create_option_form_for<'a>(
        &'a self,
        user: &'a U,
        form: &'a FormSpec,
    ) -> BoxFuture<'a, (schema::Form, FieldAccess)> {
        Box::pin(async move {
            let (_, access) = form_for(form, user).await?;
            let access = create_access(self, &self.edit_form(), user, access).await?;
            Ok((form.to_schema_for(&access), access))
        })
    }

    fn create_option_form_problems(&self, form: &FormSpec) -> Vec<String> {
        let own = &self.parts.form;
        let mut problems: Vec<String> = form
            .fields()
            .filter(|field| !own.fields().any(|own| own.name() == field.name()))
            .map(|field| {
                format!(
                    "the resource's own form has no field `{}`, which it could save",
                    field.name()
                )
            })
            .collect();
        let missing = own.left_out_of(form, &self.parts.facts.required);
        if !missing.is_empty() {
            let names: Vec<String> = missing.iter().map(|name| format!("`{name}`")).collect();
            problems.push(format!(
                "it leaves out {}, whose column the model requires and the resource's own form fills on a create: add \
                 the field",
                names.join(", ")
            ));
        }
        problems.extend(save_buttons_problem(form, "it"));
        if let Err(error) = form.check(&self.parts.facts.required) {
            problems.push(error.to_string());
        }
        problems
    }

    fn form_fields(&self) -> Vec<&Field> {
        self.parts.form.fields().collect()
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        self.parts.form.actions().collect()
    }

    fn table_actions_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, TableActions> {
        Box::pin(async move {
            let mut actions = TableActions {
                record_actions: self.parts.record_actions.schema_for(user).await?,
                toolbar_actions: self.parts.toolbar_actions.schema_for(user).await?,
            };
            self.add_to_table_actions(user, &mut actions).await?;
            Ok(actions)
        })
    }

    fn is_table_read_only<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(table_for(self.table(), Some(user)).await?.is_read_only()) })
    }

    fn page_header_for<'a>(&'a self, user: &'a U, page: RecordLessPage) -> BoxFuture<'a, PageHeader> {
        if self.related_resource().is_some() {
            return Box::pin(async { Ok(PageHeader::default()) });
        }
        Box::pin(async move {
            let parts = &self.parts;
            let actions = match page {
                RecordLessPage::Index => &parts.index_actions,
                RecordLessPage::Create => &parts.create_actions,
            };
            let mut states = actions.record_less_states(user).await?;
            let shows_toolbar = page == RecordLessPage::Index && !self.is_table_read_only(user).await?;
            if shows_toolbar {
                states.extend(parts.toolbar_actions.record_less_states(user).await?);
            }
            for (ability, name) in [
                (ResourceAbility::Export, BuiltinActionName::Export),
                (ResourceAbility::Import, BuiltinActionName::Import),
            ] {
                if states.contains_key(name.as_str()) && !self.can(user, ability).await? {
                    states.remove(name.as_str());
                }
            }
            let mut badges = actions.badges(user, &states);
            if shows_toolbar {
                badges.extend(parts.toolbar_actions.badges(user, &states));
            }
            let mut header = PageHeader {
                actions: actions.header_for(user, &states).await?,
                states,
                badges,
            };
            if page == RecordLessPage::Index {
                self.add_to_list_header(user, &mut header).await?;
            }
            Ok(header)
        })
    }

    fn has_count_badges(&self, page: RecordLessPage) -> bool {
        let parts = &self.parts;
        match page {
            RecordLessPage::Index => parts.index_actions.has_count_badges() || parts.toolbar_actions.has_count_badges(),
            RecordLessPage::Create => parts.create_actions.has_count_badges(),
        }
    }

    fn page_headers(&self) -> PageHeaders {
        if self.related_resource().is_some() {
            return PageHeaders::default();
        }
        let mut headers = PageHeaders {
            index: self.parts.index_actions.to_schema(),
            create: self.parts.create_actions.to_schema(),
            edit: self.parts.edit_actions.to_schema(),
            view: self.parts.view_actions.to_schema(),
        };
        self.add_to_page_headers(&mut headers);
        headers
    }

    fn offers_impersonation(&self) -> bool {
        let parts = &self.parts;
        self.related_resource().is_none()
            && crate::macro_support::offers_impersonation(&[
                &parts.record_actions,
                &parts.edit_actions,
                &parts.view_actions,
            ])
    }

    fn relation_managers(&self) -> &[RelationManager<U>] {
        &self.parts.relation_managers
    }

    fn header_widgets(&self) -> &[WidgetConfiguration<U>] {
        match self.shown_lens() {
            Some(_) => &[],
            None => &self.parts.header_widgets,
        }
    }

    fn footer_widgets(&self) -> &[WidgetConfiguration<U>] {
        match self.shown_lens() {
            Some(_) => &[],
            None => &self.parts.footer_widgets,
        }
    }

    fn board_column(&self) -> Option<schema::SelectColumn> {
        self.table().board.as_deref().map(BoardSpec::select_schema)
    }

    fn live_events(&self) -> &[LiveEvent] {
        self.table().live_events()
    }

    fn ai_access(&self) -> &Exposure {
        match self.related_resource() {
            Some(related) => related.schema().ai_access(),
            None => self.ai.as_deref().unwrap_or(&self.parts.ai),
        }
    }

    fn api_access(&self) -> &Exposure {
        &self.parts.api
    }

    fn program_access(&self) -> &Exposure {
        &self.parts.program
    }

    fn exposed_schema<'a>(&'a self, user: &'a U, exposure: &'a Exposure) -> BoxFuture<'a, ExposedSchema> {
        if self.related_resource().is_some() {
            return Box::pin(async { Err(laravel::abort(404)) });
        }
        Box::pin(async move {
            let parts = &self.parts;
            let records = [
                &parts.record_actions,
                &parts.index_actions,
                &parts.create_actions,
                &parts.edit_actions,
                &parts.view_actions,
            ];
            let actions = ExposedActions {
                records: &records,
                toolbar: &parts.toolbar_actions,
            };
            let access = form_access(&parts.form, user).await?;
            let table = table_for(self.table(), Some(user)).await?;
            let schema = exposed_schema(&parts.form, &access, &table, actions, user, exposure).await?;
            Ok(if parts.writes.version_check {
                schema
            } else {
                schema.without_versions()
            })
        })
    }
}
