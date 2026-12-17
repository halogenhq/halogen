use std::sync::Arc;

use schemars::Schema;
use serde_json::{Map, Value};

use super::{DeclaredResource, ResourceParts, ResourceSchema};
use crate::action::run::{modal_access, modal_with};
use crate::broadcast::LiveEvent;
use crate::entries::infolist::InfolistSpec;
use crate::form::{Field, FieldAccess, FormSpec};
use crate::macro_support::{FormActionEntry, fill_access, form_access, form_for, resource_table, table_for};
use crate::relation_manager::RelationManager;
use crate::resource::engine::options::offer_related;
use crate::resource::{
    BoxFuture, ExposedActions, ExposedSchema, Exposure, PageHeader, PageHeaders, RecordLessPage, ResourceAbility,
    ResourceAuthorization, SchemaAnswer, TableActions, TableActionsAccess, TableAnswer, exposed_schema,
};
use crate::schema::{self, BuiltinActionName};
use crate::table::spec::TableSpec;
use crate::widgets::WidgetConfiguration;
use crate::{PanelUser, Resource};

impl<U: PanelUser> ResourceParts<U> {
    /// The resource's schema with every field, column and action, which its revision hashes.
    pub fn declared_schema(&self) -> schema::Resource {
        schema::Resource {
            form: self.form.to_schema(),
            infolist: self.infolist.as_ref().map(InfolistSpec::to_schema),
            table: schema::Table {
                record_actions: self.record_actions.to_schema(),
                toolbar_actions: self.toolbar_actions.to_schema(),
                ..self.table_schema(&self.table)
            },
            ..self.settings()
        }
    }

    async fn transfer_access(&self, action: BuiltinActionName, user: Option<&U>) -> laravel::Result<FieldAccess> {
        match user {
            Some(user) => modal_access(self.options_form(action), user).await,
            None => Ok(FieldAccess::default()),
        }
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
            record_route_key_name: self.model.route_key.into(),
            record_title_attribute: self.facts.title_attribute.map(String::from),
            max_content_width: self.facts.max_content_width,
            form_actions_are_sticky: self.facts.form_actions_are_sticky,
            autosave: self.facts.autosave,
            ..schema::Resource::default()
        }
    }
}

impl<U: PanelUser> ResourceSchema<U> for DeclaredResource<'_, U> {
    fn declared(&self) -> schema::Resource {
        schema::Resource {
            slug: self.slug().to_owned(),
            breadcrumbs: self.breadcrumbs(),
            ..self.parts.declared_schema()
        }
    }

    fn attribute_schema(&self, name: &str) -> Option<Schema> {
        let mut columns = self.parts.table.iter_columns();
        let entries = self.parts.infolist.iter().flat_map(InfolistSpec::all_entries);
        let is_computed = columns.any(|column| column.name() == name && column.is_computed())
            || entries.into_iter().any(|shown| shown.entry.computes(name));
        if is_computed {
            return None;
        }
        self.parts.model.attribute_schema(name)
    }

    fn formats_state(&self, name: &str) -> bool {
        let mut fields = self.parts.form.fields();
        fields.any(|field| field.name() == name && field.formats_state())
    }

    fn computed_entries(&self) -> Vec<Vec<&'static str>> {
        let infolists = self.parts.infolist.iter().chain(self.parts.table.expansion());
        infolists.flat_map(InfolistSpec::computed_paths).collect()
    }

    fn revision(&self) -> laravel::Result<Arc<str>> {
        self.parts.revisions.current(|| {
            let every_column = self.parts.table.for_access(&Default::default());
            (self.parts.declared_schema(), self.parts.table_schema(&every_column))
        })
    }

    fn table_answer<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, TableAnswer> {
        Box::pin(async move {
            let table = table_for(&self.parts.table, user).await?;
            let reorderable = match user {
                Some(user) if table.is_reorderable() && !table.is_read_only() => self.can_reorder(user).await?,
                _ => false,
            };
            Ok(TableAnswer {
                access: table.seen().clone(),
                reorderable,
                export_options: self.parts.transfer_access(BuiltinActionName::Export, user).await?,
                import_options: self.parts.transfer_access(BuiltinActionName::Import, user).await?,
                ..TableAnswer::default()
            })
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
            Ok(SchemaAnswer {
                slug: self.slug().to_owned(),
                breadcrumbs: self.breadcrumbs(),
                table: self.table_answer(user).await?,
                actions,
                infolist: match &self.parts.infolist {
                    Some(infolist) => infolist.access(user).await?,
                    None => Default::default(),
                },
                ..SchemaAnswer::default()
            })
        })
    }

    fn table_schema_for(&self, answer: &TableAnswer) -> schema::Table {
        let seen = self.parts.table.for_access(&answer.access);
        let mut table = self.parts.table_schema(&seen);
        table.reorderable &= answer.reorderable;
        let options = |action, access| modal_with(self.parts.options_form(action), access);
        if let Some(exporter) = &mut table.exporter {
            exporter.options = options(BuiltinActionName::Export, &answer.export_options);
        }
        if let Some(importer) = &mut table.importer {
            importer.options = options(BuiltinActionName::Import, &answer.import_options);
        }
        for filter in &self.parts.facts.relation_filters {
            seen.fill_relationship_options(&mut table, filter, Vec::new());
        }
        table
    }

    fn schema_for(&self, answer: &SchemaAnswer) -> schema::Resource {
        let mut table = self.table_schema_for(&answer.table);
        if let Some(actions) = &answer.actions {
            table.record_actions = self.parts.record_actions.to_schema_for(&actions.record_actions);
            table.toolbar_actions = self.parts.toolbar_actions.to_schema_for(&actions.toolbar_actions);
        }
        schema::Resource {
            slug: answer.slug.clone(),
            breadcrumbs: answer.breadcrumbs.clone(),
            infolist: self
                .parts
                .infolist
                .as_ref()
                .map(|infolist| infolist.to_schema_for(&answer.infolist)),
            table,
            ..self.parts.settings()
        }
    }

    fn offer_related<'a>(
        &'a self,
        user: Option<&'a U>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
        table: &'a mut schema::Table,
    ) -> BoxFuture<'a, ()> {
        let filters = &self.parts.facts.relation_filters;
        if filters.is_empty() {
            return Box::pin(async { Ok(()) });
        }
        offer_related(&self.parts.table, filters, user, related, table)
    }

    fn form_access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Arc<FieldAccess>> {
        Box::pin(form_access(self, &self.parts.form, user))
    }

    fn create_form_access<'a>(&'a self, user: &'a U, fill: Map<String, Value>) -> BoxFuture<'a, FieldAccess> {
        Box::pin(fill_access(self, &self.parts.form, user, fill, self.parts.facts.decode))
    }

    fn form_schema_for(&self, access: &FieldAccess) -> schema::Form {
        self.parts.form.to_schema_for(access)
    }

    fn create_option_form_for<'a>(
        &'a self,
        user: &'a U,
        form: &'a FormSpec,
    ) -> BoxFuture<'a, (schema::Form, FieldAccess)> {
        Box::pin(form_for(self, form, user))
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
            Ok(TableActions {
                record_actions: self.parts.record_actions.schema_for(user).await?,
                toolbar_actions: self.parts.toolbar_actions.schema_for(user).await?,
            })
        })
    }

    fn is_table_read_only<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(table_for(&self.parts.table, Some(user)).await?.is_read_only()) })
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
            if page == RecordLessPage::Index {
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
            if page == RecordLessPage::Index {
                badges.extend(parts.toolbar_actions.badges(user, &states));
            }
            Ok(PageHeader {
                actions: actions.schema_for(user).await?,
                states,
                badges,
            })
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
        PageHeaders {
            index: self.parts.index_actions.to_schema(),
            create: self.parts.create_actions.to_schema(),
            edit: self.parts.edit_actions.to_schema(),
            view: self.parts.view_actions.to_schema(),
        }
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
        &self.parts.header_widgets
    }

    fn footer_widgets(&self) -> &[WidgetConfiguration<U>] {
        &self.parts.footer_widgets
    }

    fn live_events(&self) -> &[LiveEvent] {
        self.parts.table.live_events()
    }

    fn mcp_access(&self) -> &Exposure {
        &self.parts.mcp
    }

    fn api_access(&self) -> &Exposure {
        &self.parts.api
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
            let access = form_access(self, &parts.form, user).await?;
            let table = table_for(&parts.table, Some(user)).await?;
            exposed_schema(&parts.form, &access, &table, actions, user, exposure).await
        })
    }
}
