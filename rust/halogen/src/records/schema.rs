use std::collections::BTreeSet;

use schemars::Schema;
use serde_json::{Value, json};

use super::files::files_of;
use super::shape::with_every_column;
use crate::Resource;
use crate::action::{ActionsSpec, BulkActionsSpec};
use crate::form::{FieldAccess, FormSpec, Operation, json_schema};
use crate::resource::unseen::{Unseen, shows_relation};
use crate::resource::{Exposure, UserTable, index_attributes, view_attributes};
use crate::schema::TableGroup;
use crate::table::{Column, PaginationMode};

/// What [`UserRecords`](super::UserRecords) takes and offers for one user, from the resource's typed
/// form, table and actions. Every JSON Schema is 2020-12, inline.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExposedSchema {
    /// The form's fields that the user may see. The HTTP API and the tools for AI leave out those that
    /// the resource keeps from them.
    pub fields: Vec<ExposedField>,
    /// The columns that the list shows the user.
    pub columns: Vec<&'static str>,
    /// The JSON Schema of the list's filters, by name.
    pub filters: Value,
    /// What the list may be sorted by.
    pub sorts: Vec<&'static str>,
    /// What the list may be grouped by.
    pub groups: Vec<TableGroup>,
    /// Whether the list searches its records.
    pub is_searchable: bool,
    /// The columns that the list's search looks in.
    pub search_columns: Vec<&'static str>,
    /// The JSON Schema of what a create takes.
    pub create: Value,
    /// The fields that a create requires and only the panel's pages fill, such as an upload. A create
    /// is refused while there is any.
    pub create_requires: Vec<&'static str>,
    /// The JSON Schema of what an update takes, every field optional.
    pub update: Value,
    /// The actions and bulk actions. The HTTP API and the tools for AI have those that the resource
    /// opens to them.
    pub actions: Vec<ExposedAction>,
    /// The page sizes that the list offers.
    pub page_sizes: Vec<u64>,
    /// The page size that the list reads when the query asks for none.
    pub default_page_size: u64,
    /// How the list pages its records.
    pub pagination: PaginationMode,
    /// The most records that the list counts, when it counts up to a limit (D42).
    pub count_limit: Option<u64>,
}

/// A field of an [`ExposedSchema`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExposedField {
    /// The field's name, its column's.
    pub name: &'static str,
    /// The field's label in the request's locale.
    pub label: String,
    /// The JSON Schema of its value, with its options as titled constants.
    pub schema: Value,
}

/// An action of an [`ExposedSchema`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ExposedAction {
    /// The action's wire name.
    pub name: String,
    /// The action's label in the request's locale.
    pub label: String,
    /// What it runs on.
    pub target: ActionTarget,
    /// Whether it destroys or unlinks what it runs on.
    pub is_destructive: bool,
    /// Whether a run offers to put back the fields that it changed.
    pub is_undoable: bool,
    /// Whether the panel asks the user before it runs.
    pub requires_confirmation: bool,
    /// Whether the panel asks for the user's password before it runs, so that only its pages run it.
    pub requires_password_confirmation: bool,
    /// Whether the panel's pages run it at the version of each record that they show.
    pub requires_version: bool,
    /// Whether it runs on the queue.
    pub is_queued: bool,
    /// Whether it answers with a file, which only the panel's pages take, so that only they run it. One on
    /// the queue leaves its file in the user's notifications instead.
    pub is_download: bool,
    /// Whether it answers with values that only the panel's pages show, and once, so that only they run it.
    pub reveals: bool,
    /// Whether its input requires a file, which only the panel's pages upload, so that only they run it.
    pub requires_file: bool,
    /// The JSON Schema of its input, or none for an action that opens a URL.
    pub input: Option<Value>,
    /// The fields of its modal, in their order, whose labels name the values of its input.
    pub fields: Vec<crate::schema::Component>,
}

impl ExposedSchema {
    /// The schema of a resource without its version check, whose reads give no version for a run to carry.
    pub(crate) fn without_versions(mut self) -> Self {
        for action in &mut self.actions {
            action.requires_version = false;
        }
        self
    }
}

impl ExposedAction {
    pub(crate) fn of(
        definition: crate::schema::Action,
        target: ActionTarget,
        is_destructive: bool,
        input: Option<Value>,
    ) -> Self {
        let mut fields = Vec::new();
        for component in definition.schema.iter().flatten() {
            modal_fields(component, &mut fields);
        }
        Self {
            fields,
            name: definition.name,
            label: definition.label,
            target,
            is_destructive,
            is_undoable: false,
            requires_confirmation: definition.requires_confirmation,
            requires_password_confirmation: definition.requires_password_confirmation,
            requires_version: definition.requires_version,
            is_queued: definition.queued,
            is_download: false,
            reveals: false,
            requires_file: false,
            input,
        }
    }

    // A program would put the values in an answer that it may keep, or lose them.
    pub(crate) fn refuse_to_reveal(&self) -> laravel::Result<()> {
        if self.reveals {
            return Err(laravel::abort_with(
                406,
                "This action answers with values that only the panel's pages show: run it there.",
            ));
        }
        Ok(())
    }

    /// Whether a user confirms the run first: a destructive action's, and one that the panel asks the
    /// user about.
    pub fn needs_confirmation(&self) -> bool {
        self.is_destructive || self.requires_confirmation
    }
}

// The fields among a modal's components and the layouts that hold them.
fn modal_fields(component: &crate::schema::Component, fields: &mut Vec<crate::schema::Component>) {
    if component.props.get("name").is_some_and(Value::is_string) {
        fields.push(component.clone());
        return;
    }
    for child in component
        .props
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Ok(child) = serde_json::from_value(child.clone()) {
            modal_fields(&child, fields);
        }
    }
}

/// What an [`ExposedAction`] runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ActionTarget {
    /// One record.
    Record,
    /// The resource as a whole, on no record.
    Resource,
    /// The records of a selection, as a bulk action.
    Records,
}

impl ActionTarget {
    /// The target's wire name: `record`, `resource` or `records`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Record => "record",
            Self::Resource => "resource",
            Self::Records => "records",
        }
    }
}

/// The action lists of a resource that [`exposed_schema`] finds the opened actions in: those of its
/// rows and its pages' headers, and its table's toolbar.
#[derive(Debug)]
pub struct ExposedActions<'a, U> {
    /// The rows' actions and the pages' headers'.
    pub records: &'a [&'a ActionsSpec<U>],
    /// The table's toolbar, with its bulk actions.
    pub toolbar: &'a BulkActionsSpec<U>,
}

/// The [`ExposedSchema`] of a resource, for `user` through an interface that opens `exposure`, which
/// the code that `#[halogen::resource]` generates calls with its form, what the user may do with its
/// fields, the table as they see it and its action lists.
///
/// # Errors
///
/// Fails when an action's input can't be checked.
pub async fn exposed_schema<U: Clone + Send + Sync + 'static>(
    form: &FormSpec,
    access: &FieldAccess,
    table: &UserTable,
    actions: ExposedActions<'_, U>,
    user: &U,
    exposure: &Exposure,
) -> laravel::Result<ExposedSchema> {
    let excluded = exposure.excluded_fields();
    let table = table.without(excluded);
    // A form may declare a field for each page, and the last one stands for it.
    let mut fields: Vec<ExposedField> = Vec::new();
    for field in form.fields().filter(|field| {
        !access.is_hidden(field.name()) && !excluded.contains(&field.name()) && !field.is_current_password()
    }) {
        fields.retain(|earlier| earlier.name != field.name());
        fields.push(ExposedField {
            name: field.name(),
            label: field.label(),
            schema: field.json_schema_for(Operation::Edit, access).to_value(),
        });
    }
    let mut create_requires = form.required_uploads(Operation::Create, access);
    // An input of the interface's own, or of a resource without pages, is the whole of what a write takes.
    let (create, update) = match exposure.input_schema() {
        Some(input) => {
            let input = input.to_value();
            (input.clone(), input)
        }
        None => {
            let create = write_schema(
                form.json_schema(Operation::Create, access).to_value(),
                excluded,
                &mut create_requires,
            );
            let update = write_schema(
                form.json_schema(Operation::Edit, access).to_value(),
                excluded,
                &mut Vec::new(),
            );
            (create, without_required(update))
        }
    };
    let search_columns = table.searchable_columns();
    Ok(ExposedSchema {
        fields,
        columns: table.iter_columns().map(Column::name).collect(),
        filters: table.filters_json_schema().to_value(),
        sorts: table.sort_names(),
        groups: table.groups_schema(),
        is_searchable: table.has_search_callback() || !search_columns.is_empty(),
        search_columns,
        create,
        create_requires,
        update,
        actions: exposed_actions(&actions, user, exposure).await?,
        page_sizes: table.pagination_page_options(),
        default_page_size: table.default_per_page(),
        pagination: table.pagination_mode(),
        count_limit: table.counts_up_to(),
    })
}

fn write_schema(mut schema: Value, excluded: &[&'static str], requires: &mut Vec<&'static str>) -> Value {
    if let Some(properties) = schema.get_mut("properties").and_then(Value::as_object_mut) {
        properties.retain(|name, _| !excluded.contains(&name.as_str()));
    }
    if let Some(required) = schema.get_mut("required").and_then(Value::as_array_mut) {
        required.retain(|name| {
            let Some(&column) = excluded.iter().find(|column| name.as_str() == Some(**column)) else {
                return true;
            };
            requires.push(column);
            false
        });
    }
    schema
}

pub(crate) fn without_required(mut schema: Value) -> Value {
    if let Some(object) = schema.as_object_mut() {
        object.remove("required");
    }
    schema
}

// The names of the actions that `exposure` opens, then those of its bulk actions.
fn opened<'a, U: Send + Sync + 'static>(
    actions: &'a ExposedActions<'a, U>,
    exposure: &'a Exposure,
) -> (Vec<&'a str>, Vec<&'a str>) {
    if !exposure.is_whole {
        return (exposure.actions().to_vec(), exposure.bulk_actions().to_vec());
    }
    let records = actions.records.iter().flat_map(|list| list.record_action_names());
    let record_less = actions.records.iter().flat_map(|list| list.record_less_names());
    (
        distinct(records.chain(record_less).chain(actions.toolbar.record_less_names())),
        distinct(actions.toolbar.names().into_iter()),
    )
}

fn distinct<'a>(names: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut seen = BTreeSet::new();
    names.filter(|name| seen.insert(*name)).collect()
}

async fn exposed_actions<U: Clone + Send + Sync + 'static>(
    actions: &ExposedActions<'_, U>,
    user: &U,
    exposure: &Exposure,
) -> laravel::Result<Vec<ExposedAction>> {
    let mut exposed = Vec::new();
    let (opened, opened_bulk) = opened(actions, exposure);
    for name in opened {
        if let Some(action) = actions.records.iter().find_map(|list| list.find(name).ok()) {
            let input = action.input_json_schema(user).await?.map(schemars::Schema::to_value);
            exposed.push(ExposedAction {
                is_undoable: action.is_undoable(),
                is_download: action.is_download() && !action.is_queued(),
                reveals: action.reveals(),
                requires_file: action.requires_file(user).await?,
                ..ExposedAction::of(
                    action.schema_for(user).await?,
                    ActionTarget::Record,
                    action.is_destructive(),
                    input,
                )
            });
            if !exposure.is_whole {
                continue;
            }
        }
        let record_less = actions
            .records
            .iter()
            .find_map(|list| list.find_record_less(name).ok())
            .or_else(|| actions.toolbar.find_record_less(name).ok());
        if let Some(action) = record_less {
            let input = action.input_json_schema(user).await?.map(schemars::Schema::to_value);
            exposed.push(ExposedAction {
                is_download: action.is_download() && !action.is_queued(),
                reveals: action.reveals(),
                requires_file: action.requires_file(user).await?,
                ..ExposedAction::of(
                    action.schema_for(user).await?,
                    ActionTarget::Resource,
                    action.is_destructive(),
                    input,
                )
            });
        }
    }
    for name in opened_bulk {
        if let Ok(action) = actions.toolbar.find(name) {
            let input = Some(action.input_json_schema(user).await?.to_value());
            exposed.push(ExposedAction {
                is_undoable: action.is_undoable(),
                is_download: action.is_download() && !action.is_queued(),
                reveals: action.reveals(),
                ..ExposedAction::of(
                    action.schema_for(user).await?,
                    ActionTarget::Records,
                    action.is_destructive(),
                    input,
                )
            });
        }
    }
    Ok(exposed)
}

/// The JSON Schemas of a list's row and of the record alone, as a client of `exposure` reads them where
/// the resource sets no representation. What each user may see differs, so no attribute is required.
pub(crate) struct DescribedRecords {
    pub(crate) row: Schema,
    pub(crate) record: Schema,
}

impl DescribedRecords {
    pub(crate) fn of<U>(resource: &dyn Resource<U>, exposure: &Exposure) -> Self {
        let declared = with_every_column(resource);
        let kept_out = Unseen::excluding(resource, exposure.excluded_fields());
        let relations = resource.schema().entry_relations();
        let is_related = |name: &str| relations.iter().any(|(relation, _)| shows_relation(name, relation));
        // A client kept from a field reads the record's own value, which no hook of the form's made.
        let is_formatted = |name: &str| kept_out.is_empty() && resource.schema().formats_state(name);
        let described = |names: Vec<String>, of_form: bool| {
            let properties = names
                .into_iter()
                .filter(|name| !kept_out.holds(name))
                .filter_map(|name| {
                    // A client kept from a field reads nothing that the resource computes.
                    let schema = match resource.schema().attribute_schema(&name) {
                        Some(_) if of_form && is_formatted(&name) => json_schema::any(),
                        Some(schema) => schema,
                        None if kept_out.is_empty() || is_related(&name) => json_schema::any(),
                        None => return None,
                    };
                    Some((name, schema.to_value()))
                })
                .collect();
            json_schema::object(properties, Vec::new(), false)
        };
        // A lens's rows hold the attributes of its own columns.
        let mut row = index_attributes(&declared);
        let mut images: Vec<&str> = resource.schema().images().iter().map(|images| images.name).collect();
        for lens in resource.navigation().lenses() {
            if let Some(shown) = resource.lens(lens.name()) {
                row.extend(index_attributes(&with_every_column(&*shown)));
                images.extend(shown.schema().images().iter().map(|images| images.name));
            }
        }
        let files: Vec<(&str, bool)> = match resource.schema().infolist() {
            Some(infolist) => infolist
                .all_entries()
                .filter_map(|shown| Some((shown.entry.base().name(), shown.entry.files()?.lists_details)))
                .collect(),
            None => resource
                .schema()
                .form_fields()
                .into_iter()
                .filter(|field| files_of(field).is_some())
                .map(|field| (field.name(), false))
                .collect(),
        };
        let described = |names, files: &[(&str, bool)], of_form| {
            let mut described = described(names, of_form);
            let properties = described.get_mut("properties").and_then(Value::as_object_mut);
            for (name, schema) in properties.into_iter().flatten() {
                if let Some((_, lists_details)) = files.iter().find(|(file, _)| file == name) {
                    *schema = if *lists_details {
                        listed_files()
                    } else {
                        addresses(schema)
                    };
                }
            }
            described
        };
        let images: Vec<(&str, bool)> = images.into_iter().map(|name| (name, false)).collect();
        Self {
            row: described(row, &images, false),
            record: described(view_attributes(&declared), &files, declared.infolist.is_none()),
        }
    }
}

// What a client of the API reads in place of the path, or of the list of paths, that `held` describes. A store's column
// has no type to tell which.
fn addresses(held: &Value) -> Value {
    let address = json!({ "type": "string", "format": "uri" });
    let types = match held.get("type") {
        Some(Value::Array(types)) => types.clone(),
        Some(kind) => vec![kind.clone()],
        None => return json!({ "type": ["string", "array", "null"], "format": "uri", "items": address }),
    };
    if types.iter().any(|kind| kind == "array") {
        json!({ "type": types, "items": address })
    } else {
        json!({ "type": ["string", "null"], "format": "uri" })
    }
}

// The files of an entry that lists each with its details.
fn listed_files() -> Value {
    let address = json!({ "type": "string", "format": "uri" });
    let ends = "When the addresses of a public file end, in seconds since 1970.";
    json!({
        "type": "array",
        "items": {
            "type": "object",
            "properties": {
                "name": { "type": "string" },
                "size": { "type": "integer" },
                "type": { "type": "string" },
                "viewer": { "enum": ["image", "pdf", "audio", "video"] },
                "url": address,
                "downloadUrl": address,
                "expiresAt": { "type": "integer", "description": ends },
            },
            "required": ["name"],
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_s_schema_leaves_out_what_the_interface_keeps_out() {
        let mut requires = Vec::new();
        let schema = write_schema(
            json!({
                "type": "object",
                "properties": { "title": {}, "fee": {} },
                "required": ["title", "fee"],
            }),
            &["fee"],
            &mut requires,
        );
        assert_eq!(
            schema,
            json!({ "type": "object", "properties": { "title": {} }, "required": ["title"] })
        );
        assert_eq!(requires, ["fee"]);
    }
}
