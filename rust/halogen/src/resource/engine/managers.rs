//! What the code of `#[halogen::relation_manager]` runs, whatever its models: the checks of its declaration, and
//! the reads and links of a manager bound to its owner record.

use std::any::TypeId;
use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::validation::{Rule, Rules};
use serde_json::Value;

use super::relations::RelatedPeek;
use crate::action::form_action::form_actions_problem;
use crate::action::run::RunInput;
use crate::action::{ActionsSpec, BulkActionsSpec, RecordLessAction};
use crate::form::save_buttons_problem;
use crate::form::state::{after_validation_problem, live_fields_problem};
use crate::form::{FormInput, FormSpec, Operation, item_form_fields, takes_uploads};
use crate::model_type::ModelType;
use crate::panel::AbilityList;
use crate::relation_manager::HeaderActions;
use crate::resource::{BoxFuture, ErasedRecord, ModelResource, Narrowing, Resource, Write, WriteKind};
use crate::schema::Icon;
use crate::schema::{ActionItem, BuiltinActionName, SelectOption};
use crate::table::TableSpec;
use crate::{Badge, PanelUser};

/// A relation manager, which `#[halogen::relation_manager]` implements: what binds it to an owner
/// record, whose related records it then reads and writes as a [`Resource`] of the related model.
pub trait ManagesRelation<U>: Send + Sync + 'static {
    /// The relation's name, such as `posts` for `User::posts`, which names the manager's tab, its
    /// URLs and its table's query string keys.
    fn relationship(&self) -> &'static str;

    /// The model whose records own the related records.
    fn owner_model(&self) -> TypeId;

    /// The related model, whose resource in the panel scopes and authorizes the manager's records.
    fn related_model(&self) -> ModelType;

    /// What keeps the manager from booting, each naming the manager: the panel reports them at boot.
    fn problems(&self) -> &[String];

    /// The manager's title, which defaults to the relation's name in title case, such as "Posts".
    fn title(&self) -> String;

    /// The tab's icon.
    fn icon(&self) -> Option<Icon>;

    /// Whether the manager has a `badge` function, which counts on its tab: the page then loads the
    /// badges after it.
    fn has_badge(&self) -> bool;

    /// Whether the manager has an `is_visible` function, which shows its tab for some owners only.
    fn has_visibility(&self) -> bool;

    /// The actions of the manager's rows and toolbar. The panel's boot asks for the database
    /// notifications of those that run on the queue and for the files disk of those that make a file.
    fn declared_actions(&self) -> Vec<crate::schema::Action>;

    /// The form that creates and edits the manager's records, whose selects' option forms the panel's
    /// boot checks. None by default.
    fn form(&self) -> Option<&FormSpec> {
        None
    }

    /// The forms of the modals of the actions of the manager's rows and toolbar, their footer actions'
    /// included, by the action's name: the panel's boot asks for the resource of each model that their
    /// relationship selects choose records of. None by default.
    fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        Vec::new()
    }

    /// The forms of the filters of the manager's table, by filter name, whose relationship selects need
    /// their models' resources as the modals' do. None by default.
    fn filter_forms(&self) -> Vec<(&str, &FormSpec)> {
        Vec::new()
    }

    /// The actions that link records to the owner or unlink them, among `attach`, `associate`,
    /// `detach` and `dissociate`, that the manager's header, rows and toolbar offer. None by default.
    fn link_actions(&self) -> Vec<&'static str> {
        Vec::new()
    }

    /// The actions of the owner that the manager's header shows, which its resource runs as its own. None by
    /// default.
    fn owner_actions(&self) -> Option<&ActionsSpec<U>> {
        None
    }

    /// The names of the header's actions, the owner's among them, in the order they show. None by default.
    fn header_order(&self) -> &[String] {
        &[]
    }

    /// The JSON Schema of the join row's values that an attach by `user` writes, its `join_row_form`'s,
    /// which a client that attaches without the panel's pages fills in. None by default, as without one.
    fn join_row_schema<'a>(&'a self, _user: &'a U) -> BoxFuture<'a, Option<Value>> {
        Box::pin(async { Ok(None) })
    }

    /// Lists in `list` what the manager's parts check, which the panel lists under its owner's
    /// resource: its actions' own `authorize` and the abilities of its form, table and modals. None by
    /// default.
    fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        let _ = list;
    }

    /// The columns of the manager's table that link to their related record, each with the related
    /// model, whose resource the panel's boot asks for. None by default.
    fn related_links(&self) -> Vec<(&'static str, ModelType)> {
        Vec::new()
    }

    /// The columns of the manager's table that peek at their related record. None by default.
    fn peeks(&self) -> Vec<RelatedPeek<'_>> {
        Vec::new()
    }

    /// The import that the manager's `fn import` configures, which the panel's boot reads for the
    /// largest file it takes, `halogen:doctor` for the table that records its rows and
    /// `halogen:prune` for the disk of its files. None by default.
    fn importer(&self) -> Option<&crate::import::Importer> {
        None
    }

    /// Whether the manager has an `fn export`, which its related resource's policy authorizes. False by default.
    fn has_export(&self) -> bool {
        false
    }

    /// The disk that the manager's `fn export` names for its files, which `halogen:prune` cleans.
    /// None by default, as for an export that keeps its files on the panel's disk.
    fn export_file_disk(&self) -> Option<&str> {
        None
    }

    /// Whether the database of the related model, where the manager's import records its rows, has
    /// [`IMPORTED_ROWS_TABLE`](crate::import::IMPORTED_ROWS_TABLE), which `halogen:doctor` checks.
    fn has_imported_rows_table(&self) -> BoxFuture<'_, bool>;

    /// The name of the connection that the related model reads, the default connection's when it
    /// names none, which `halogen:doctor` reports a missing
    /// [`IMPORTED_ROWS_TABLE`](crate::import::IMPORTED_ROWS_TABLE) once for.
    fn imported_rows_connection(&self) -> Option<&'static str>;

    /// Deletes the record of the rows of `imports`, the IDs of old imports, on the related model's
    /// database, as `halogen:prune` does for a resource's imports.
    fn prune_imported_rows<'a>(&'a self, imports: &'a [String]) -> BoxFuture<'a, ()>;

    /// Whether the manager's `fn export` can queue, which needs the panel's database notifications.
    /// False by default.
    fn has_queued_export(&self) -> bool {
        false
    }

    /// Whether the manager lists a resource nested under the owner's
    /// ([`RelationManagers::resource`](crate::relation_manager::RelationManagers::resource)), which the panel's
    /// resource of the related model must then be. False by default.
    fn lists_nested_resource(&self) -> bool {
        false
    }

    /// The manager of `owner`'s related records, which `related`, the related model's resource,
    /// scopes and authorizes. `owner` is the owner's record, which its resource found and authorized
    /// (see [`ResourceAuthorization::owner`](crate::resource::ResourceAuthorization::owner)), and which the
    /// manager copies. A record of another model is a `500`.
    fn bind<'a>(
        &'a self,
        owner: &ErasedRecord<'_>,
        related: RelatedResource<'a, U>,
    ) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>>;
}

/// The panel's resource of a manager's related records, with the resource that it nests under, if any.
pub struct RelatedResource<'a, U> {
    /// The resource of the related model.
    pub resource: &'a dyn Resource<U>,
    /// The resource whose records' pages hold its own, for a nested one.
    pub parent: Option<&'a dyn Resource<U>>,
}

impl<U> Clone for RelatedResource<'_, U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> Copy for RelatedResource<'_, U> {}

impl<U> std::fmt::Debug for RelatedResource<'_, U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RelatedResource")
            .field("resource", &self.resource.identity().slug())
            .field("parent", &self.parent.map(|parent| parent.identity().slug()))
            .finish()
    }
}

/// A relation manager bound to its owner record: a [`Resource`] of the owner's related records,
/// whose writes keep them related, and which links records to the owner and unlinks them.
pub trait BoundRelation<U>: Resource<U> {
    /// What the tab's badge shows for the owner, as the manager's `badge` function counts it: none
    /// without one.
    fn badge(&self) -> BoxFuture<'_, Option<Badge>>;

    /// Whether `user` has the manager's tab for the owner, as the manager's `is_visible` function
    /// decides: always without one. The endpoints of a hidden manager are a `404`.
    fn is_visible(&self, user: &U) -> bool;

    /// The table's header actions, but the owner's, that `user` may run: `CreateAction` when the related resource lets
    /// them create, and `AttachAction` and `AssociateAction` when it lets them list its records.
    fn header_actions_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Vec<ActionItem>>;

    /// Runs the header action named `action`, `attach` or `associate`, on the records whose keys are
    /// `keys`: each must be one that [`linkable`](Self::linkable) offers. An action that the manager
    /// doesn't have is a `404`, one the user may not run a `403`, and a record it can't link a `422`.
    /// An attach writes each join row with the values of the manager's `join_row_form` in `input`,
    /// the modal's, once they pass its fields' rules.
    fn link<'a>(&'a self, user: &'a U, action: &'a str, keys: &'a [String], input: &'a RunInput) -> BoxFuture<'a, ()>;

    /// The records that the header action named `action` may link, at most
    /// [`OPTIONS_LIMIT`](crate::form::OPTIONS_LIMIT) of them: those of the related resource's query
    /// scope that the owner isn't related to yet, whose title contains `search`, labelled by it.
    fn linkable<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        search: Option<&'a str>,
    ) -> BoxFuture<'a, Vec<SelectOption>>;

    /// How the list of the related resource narrows to the records that the header action named
    /// `action` may link, for the table that its picker opens, as
    /// [`pick_from_table`](crate::relation_manager::ManagerModal::pick_from_table) asks. An action without one is a `404`.
    fn linkable_table<'a>(&'a self, user: &'a U, action: &'a str) -> BoxFuture<'a, Narrowing>;

    /// Adds the columns of each record's join row that the table's
    /// [`join_row`](crate::table::TextColumn::join_row) columns show to `user` to `records`, a page
    /// of the manager's records as [`index`](crate::resource::ResourceReads::index) gives them, rendered as
    /// the columns show them, with one query.
    fn add_join_rows<'a>(&'a self, user: &'a U, records: &'a mut Value) -> BoxFuture<'a, ()>;
}

/// The field of `AttachAction`'s and `AssociateAction`'s modal that holds the keys of the records to
/// link.
pub const LINKED: &str = "records";

/// The panel's resource of a manager's related model, whose `TypeId` is `model`: its scope and
/// policy bound the manager's records, and the static checks of the built-in actions in the manager's
/// rows and toolbar, such as `EditAction`'s, reach it here. A model without a resource in the panel
/// is a `404`, as the manager's tab is then absent.
pub async fn related_resource<U: PanelUser>(model: TypeId) -> laravel::Result<Arc<dyn Resource<U>>> {
    let panel = crate::panel::current::<U>().await?;
    panel.resource_of(model).cloned().ok_or_else(|| laravel::abort(404))
}

/// Whether the action named `name` in a manager's rows or toolbar needs the related policy's `update`
/// on its record beside its own `authorize`: every action that changes the record does, which is
/// all but `ViewAction` and the deletes, whose own abilities are `view` and `delete`.
pub fn needs_update(name: &str) -> bool {
    ![BuiltinActionName::View.as_str(), BuiltinActionName::Delete.as_str()].contains(&name)
}

/// The route keys of the records of `page`, a page of a list's records as
/// [`index`](crate::resource::ResourceReads::index) gives them, whose route key is the attribute
/// `route_key`.
pub fn page_keys(page: &Value, route_key: &str) -> Vec<String> {
    page["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| crate::macro_support::option_text(&record[route_key]))
        .collect()
}

/// Adds the values of the join-row columns that `table` shows, from each record's join row in
/// `join_rows`, which holds them by route key, to the records of `page`, whose route key is the
/// attribute `route_key`, rendered as the columns show them. A record without a join row shows
/// none.
pub fn add_join_rows(page: &mut Value, route_key: &str, table: &TableSpec, join_rows: &BTreeMap<String, Value>) {
    let Some(records) = page.get_mut("data").and_then(Value::as_array_mut) else {
        return;
    };
    let columns: Vec<_> = table
        .shown_columns()
        .filter(|column| column.column().join_row_type().is_some())
        .collect();
    for record in records {
        let join_row = crate::macro_support::option_text(&record[route_key]).and_then(|key| join_rows.get(&key));
        let Value::Object(record) = record else {
            continue;
        };
        for column in &columns {
            let name = column.column().name();
            let mut value = join_row.map_or(Value::Null, |join_row| join_row[name].clone());
            column.render_value(&mut value);
            record.insert(name.to_owned(), value);
        }
    }
}

/// The built-in Export and Import that a relation manager with `fn export` and `fn import` shows in
/// its header, to the users whom `exports` and `imports` tell.
pub(crate) fn exchange_actions(exports: bool, imports: bool) -> Vec<ActionItem> {
    [
        (exports, BuiltinActionName::Export),
        (imports, BuiltinActionName::Import),
    ]
    .into_iter()
    .filter(|(shown, _)| *shown)
    .map(|(_, name)| ActionItem::from(RecordLessAction::<()>::builtin_schema(name)))
    .collect()
}

/// The input that `user` gave the fields of `form`, a manager's `join_row_form`, in `input`, the
/// attach modal's, once it passes the fields' rules, for the attach to take column by column. A check
/// keeps the errors of the fields that it asks about.
pub async fn validate_join_row<U: Send + Sync + 'static>(
    form: &FormSpec,
    user: &U,
    input: &RunInput,
) -> laravel::Result<FormInput> {
    let unique = |_| -> Rule { unreachable!("the boot check refuses a join-row form's unique field") };
    FormInput::validate(
        form,
        Operation::Create,
        user,
        Write::unversioned(WriteKind::Form, input.values.clone()).asking(input.check.clone()),
        None,
        Rules::new(),
        &[],
        unique,
    )
    .await
}

/// What keeps `form`, `manager`'s `join_row_form`, from filling the rows of the join row `row` that
/// the attach writes through `columns`, those that the form's body names: what a form's check and
/// an action's modal refuse, a field of another column, a `unique` field, which the join table's
/// index decides, a relationship select, whose records no resource of the join row scopes, and a
/// select that loads its options or a file field, which the attach modal doesn't serve.
pub fn join_row_problems(manager: &str, row: &str, form: &FormSpec, columns: &[&str]) -> Vec<String> {
    let mut problems = Vec::new();
    if let Err(error) = form.check(&[]) {
        problems.push(format!("{manager}'s `join_row_form`: {error}"));
    }
    let modal = format!("{manager}'s attach modal");
    problems.extend(live_fields_problem(form, &modal));
    problems.extend(after_validation_problem(form, &modal));
    problems.extend(form_actions_problem(form, &modal));
    problems.extend(save_buttons_problem(form, &modal));
    for field in form.fields() {
        let name = field.name();
        if !columns.contains(&name) {
            problems.push(format!(
                "{manager} can't save the join-row field `{name}`: write its column as `{row}::{name}` in \
                 `join_row_form()`"
            ));
        }
        if field.is_unique() || field.has_unique_in() {
            problems.push(format!(
                "{manager}'s `join_row_form` checks `{name}` with `unique`, which a join row can't take: \
                 give the join table a unique index"
            ));
        }
    }
    let fields = form
        .fields()
        .map(|field| (field.name().to_owned(), field))
        .chain(item_form_fields(form.fields()));
    for (path, field) in fields {
        if field.relationship().is_some() || field.morph().is_some() {
            problems.push(format!(
                "{manager}'s `join_row_form` has `{path}` as a relationship select, whose records no resource \
                 of the join row scopes: give it `options`"
            ));
        } else if field.options_from().is_some() || field.search_options().is_some() {
            problems.push(format!(
                "{manager}'s `join_row_form` has `{path}` load its options from the server, which the attach \
                 modal doesn't serve: give it `options`"
            ));
        }
    }
    if takes_uploads(form) {
        problems.push(format!(
            "{manager}'s `join_row_form` has a file field, which a relation manager's modal doesn't upload"
        ));
    }
    problems
}

/// What keeps `manager`'s rows from offering a copy, which the related resource makes through its own create.
fn copy_problem<U: Send + Sync + 'static>(manager: &str, record_actions: &ActionsSpec<U>) -> Option<String> {
    record_actions.copies_records().then(|| {
        format!(
            "{manager}'s `record_actions` shows `ReplicateAction`, which copies a record through its resource's \
             create: show it on the related resource's own pages"
        )
    })
}

/// What keeps `manager`'s actions from linking and unlinking records: `#[halogen::relation_manager]`
/// compiles the writes of `compiled`, the actions that the manager's own functions name, and an
/// action that another function adds to their lists shows without its write. A manager copies no record either.
pub fn link_problems<M: ModelResource>(
    manager: &str,
    header_actions: &HeaderActions<M>,
    record_actions: &ActionsSpec<M::User>,
    toolbar_actions: &BulkActionsSpec<M::User>,
    compiled: &[BuiltinActionName],
) -> Vec<String> {
    use BuiltinActionName::{Associate, Attach, Detach, Dissociate};
    [
        ("header_actions", Attach, "AttachAction"),
        ("header_actions", Associate, "AssociateAction"),
        ("record_actions", Detach, "DetachAction"),
        ("record_actions", Dissociate, "DissociateAction"),
        ("toolbar_actions", Detach, "DetachBulkAction"),
        ("toolbar_actions", Dissociate, "DissociateBulkAction"),
    ]
    .into_iter()
    .filter(|(_, name, _)| !compiled.contains(name))
    .filter(|(place, name, _)| match *place {
        "header_actions" => header_actions
            .iter()
            .any(|entry| entry.action().name() == name.as_str()),
        "record_actions" => record_actions.has_builtin(*name),
        _ => toolbar_actions.has_builtin(*name),
    })
    .map(|(place, _, action)| {
        format!(
            "{manager}'s `{place}` shows `{action}`, which it takes from another function, so the manager doesn't \
             compile its write: name `{action}` in `{place}` itself"
        )
    })
    .chain(copy_problem(manager, record_actions))
    .collect()
}

/// The actions among `attach`, `associate`, `detach` and `dissociate` that a manager offers: attach and associate when
/// its header has them, and detach and dissociate when its rows or its toolbar do, as `places` list them.
pub fn link_actions(attaches: bool, associates: bool, places: &[Vec<ActionItem>]) -> Vec<&'static str> {
    let declared = |name: BuiltinActionName| {
        places
            .iter()
            .flatten()
            .flat_map(ActionItem::actions)
            .any(|action| action.name == name.as_str())
    };
    [
        (BuiltinActionName::Attach, attaches),
        (BuiltinActionName::Associate, associates),
        (BuiltinActionName::Detach, declared(BuiltinActionName::Detach)),
        (BuiltinActionName::Dissociate, declared(BuiltinActionName::Dissociate)),
    ]
    .into_iter()
    .filter(|(_, offered)| *offered)
    .map(|(name, _)| name.as_str())
    .collect()
}

/// The JSON Schema of the join row's values that `form`, a manager's `join_row_form`, takes of `user` on an attach.
pub async fn join_row_schema<U: Send + Sync + 'static>(form: &FormSpec, user: &U) -> laravel::Result<Value> {
    Ok(form
        .json_schema(Operation::Create, &form.access(user).await?)
        .to_value())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    use crate::ready::ready;

    #[laravel::model::join_row(table = "category_tag")]
    struct Beat {
        lead_editor: bool,
        notes: Option<String>,
    }

    struct Editor {
        is_admin: bool,
    }

    fn read_notes(editor: &Editor) -> bool {
        editor.is_admin
    }

    #[test]
    fn each_record_of_a_page_takes_the_rendered_columns_of_its_join_row_that_the_user_sees() {
        use crate::table::{IconColumn, Table, TextColumn};

        struct Tag;

        let table = Table::<Tag>::new().columns((
            IconColumn::join_row(Beat::lead_editor).boolean(),
            TextColumn::join_row(Beat::notes).markdown().visible_for(read_notes),
        ));
        let table = TableSpec::from(table);
        let page = || {
            json!({
                "data": [{ "slug": "news", "name": "News" }, { "slug": "tutorials", "name": "Tutorials" }],
                "total": 2,
            })
        };
        let join_rows = BTreeMap::from([(
            "news".to_owned(),
            json!({ "lead_editor": true, "notes": "**Lead** <script>alert(1)</script>", "since": "2024-03-01" }),
        )]);
        assert_eq!(page_keys(&page(), "slug"), ["news", "tutorials"]);

        let mut admins = page();
        let admin = ready(table.for_user(Some(&Editor { is_admin: true }))).unwrap();
        add_join_rows(&mut admins, "slug", &admin, &join_rows);
        assert_eq!(
            admins["data"],
            json!([
                { "slug": "news", "name": "News", "lead_editor": true, "notes": "<strong>Lead</strong> " },
                { "slug": "tutorials", "name": "Tutorials", "lead_editor": null, "notes": null },
            ])
        );

        let mut writers = page();
        let writer = ready(table.for_user(Some(&Editor { is_admin: false }))).unwrap();
        add_join_rows(&mut writers, "slug", &writer, &join_rows);
        assert_eq!(
            writers["data"],
            json!([
                { "slug": "news", "name": "News", "lead_editor": true },
                { "slug": "tutorials", "name": "Tutorials", "lead_editor": null },
            ])
        );
    }

    #[test]
    fn the_schema_of_a_join_row_names_the_options_that_its_user_may_choose() {
        use crate::form::{Form, Select};
        use crate::model_column::fixtures::Post;

        let form = Form::<Post>::new().components((Select::new(Post::TITLE)
            .options([("lead", "Lead"), ("guest", "Guest")])
            .disabled_options_with(|value, offer| {
                value == "lead" && offer.user::<Editor>().is_some_and(|editor| !editor.is_admin)
            }),));
        let choices = |is_admin| {
            let schema = ready(join_row_schema(&form.spec, &Editor { is_admin })).unwrap();
            schema["properties"]["title"]["oneOf"].as_array().map(Vec::len)
        };
        assert_eq!((choices(true), choices(false)), (Some(2), Some(1)));
    }

    #[test]
    fn a_join_row_form_holds_only_what_the_attach_writes() {
        use crate::form::{Form, Select, TextInput, Toggle};
        use crate::model_column::fixtures::Post;

        let problems = |form: &Form<Post>, columns: &[&str]| {
            join_row_problems("BeatsRelationManager", "Beat", &form.spec, columns)
        };
        let form = || Form::<Post>::new().components((Toggle::new(Post::PUBLISHED), TextInput::new(Post::TITLE)));
        assert!(problems(&form(), &["published", "title"]).is_empty());
        // A field that a helper adds is no column of the body's, whose value the attach would drop.
        assert_eq!(
            problems(&form(), &["published"]),
            [
                "BeatsRelationManager can't save the join-row field `title`: write its column as `Beat::title` in \
              `join_row_form()`"
            ]
        );

        let invalid = Form::<Post>::new().components((TextInput::new(Post::TITLE).regex("("),));
        let found = problems(&invalid, &["title"]);
        assert!(
            found[0].starts_with("BeatsRelationManager's `join_row_form`: `title` has an invalid regex `(`: "),
            "{found:?}"
        );

        let loaded = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            Select::new(Post::TITLE).options_with(Post::PUBLISHED, |_: bool| async { Ok([("a", "A")]) }),
        ));
        assert_eq!(
            problems(&loaded, &["published", "title"]),
            [
                "BeatsRelationManager's `join_row_form` has `title` load its options from the server, which the \
              attach modal doesn't serve: give it `options`"
            ]
        );
    }
}
