//! The source of a generated resource, policy, export and import.

use laravel::str::Str;

use super::Uses;
use crate::console::model::{Enum, Kind, Model, PROSE, Table};
use crate::console::project::Project;
use crate::model_column::label_for;

/// A `#[belongs_to]` relation of a model, as `user` with its key in `user_id`, which a
/// relationship select writes and a relationship filter constrains.
#[derive(Debug)]
pub(in crate::console) struct Relation {
    /// The relation, such as `user`.
    pub name: String,
    /// The model's column that holds the related record's key, such as `user_id`.
    pub column: String,
    pub model: String,
    /// The module that imports the model, such as `crate::models`.
    pub module: String,
    /// The related model's text column that labels its records.
    pub title: String,
    /// Whether the panel has a resource of the related model. A select and a filter need it, and without it a text input
    /// takes the key.
    pub is_listed: bool,
}

impl Relation {
    /// The select of `model`'s form that writes the key.
    pub(in crate::console) fn select(&self, model: &str) -> String {
        let Self {
            name,
            column,
            model: related,
            title,
            ..
        } = self;
        format!(
            "Select::relationship({model}::{column}, {related}::{title}).label(\"{}\")",
            label_for(name)
        )
    }

    /// The filter of `model`'s table by the related record.
    pub(in crate::console) fn filter(&self, model: &str) -> String {
        let Self {
            name,
            model: related,
            title,
            ..
        } = self;
        format!(
            "SelectFilter::relationship({model}::{name}, {related}::{title}).label(\"{}\")",
            label_for(name)
        )
    }
}

/// What the resource is generated from.
pub(in crate::console) struct Resource<'a> {
    pub model: &'a Model,
    /// The module that imports the model, such as `crate::models`.
    pub module: &'a str,
    /// The module that exports the policy, such as `crate::policies`.
    pub policy_module: &'a str,
    /// The model's table as its database has it, which sizes and checks the generated fields.
    pub table: Option<&'a Table>,
    pub relations: &'a [Relation],
    /// The column that labels the records, or else the model's [`title_column`](Model::title_column).
    pub record_title_attribute: Option<&'a str>,
    /// Whether the list creates and edits the records in modals, with no create or edit page.
    pub simple: bool,
    /// The module that exports the relation managers, such as `crate::admin::relation_managers`.
    pub manager_module: &'a str,
    /// The relation managers of the model's relations, such as `PostsRelationManager`.
    pub managers: &'a [String],
}

/// The columns that the model fills in itself, which a form never writes.
pub(in crate::console) const MANAGED: [&str; 4] = ["id", "created_at", "updated_at", "deleted_at"];

impl Resource<'_> {
    /// The resource, from the template `resource.rs.stub`.
    pub(in crate::console) fn render(&self, project: &Project) -> String {
        let model = &self.model.name;
        let policy = format!("{model}Policy");
        let mut body = Body::new(self.model, self.module, self.relations, &[], self.table);
        body.uses.add(self.policy_module, &policy);

        let mut args = vec![format!("model = {model}"), format!("policy = {policy}")];
        if let Some(title) = self.record_title_attribute.or_else(|| self.model.title_column()) {
            args.push(format!("record_title_attribute = {model}::{title}"));
            if self
                .model
                .fields
                .iter()
                .any(|f| f.name == title && f.kind == Kind::Text && !f.hidden)
            {
                args.push(format!("globally_searchable_attributes = [{model}::{title}]"));
            }
        }
        if self.simple {
            args.push("simple".to_owned());
        }
        let args = if args.len() > 3 {
            format!("\n    {}\n", args.join(",\n    "))
        } else {
            args.join(", ")
        };
        let mut managers = String::new();
        if !self.managers.is_empty() {
            body.uses.add("halogen::relation_manager", "RelationManagers");
            for manager in self.managers {
                body.uses.add(self.manager_module, manager);
            }
            managers = format!("\n{}", relation_managers_method(project, self.managers));
        }
        project.render(
            "resource.rs.stub",
            &[
                ("uses", &body.uses.lines()),
                ("arguments", &args),
                ("resource", &format!("{model}Resource")),
                ("model", model),
                ("form", &body.form()),
                ("table", &body.table()),
                ("managers", &managers),
            ],
        )
    }
}

/// What a relation manager is generated from: the owner model's relation, such as `User::posts`, and
/// its related model.
pub(in crate::console) struct RelationManager<'a> {
    pub owner: &'a str,
    /// The modules that import the owner and the related model, such as `crate::models`.
    pub owner_module: &'a str,
    pub related_module: &'a str,
    pub relation: &'a str,
    pub related: &'a Model,
    /// Whether the relation links its records through a join table, as a `#[belongs_to_many]` does,
    /// so that the manager attaches and detaches them.
    pub many: bool,
    /// The related model's columns that relate a record to the owner, its foreign key or its morph's
    /// type and key, which the relation fills in, so the form leaves them out.
    pub filled: &'a [String],
    pub relations: &'a [Relation],
    /// The related model's table, when its database could read it.
    pub table: Option<&'a Table>,
}

impl RelationManager<'_> {
    /// The manager's type: `PostsRelationManager` for `posts`.
    pub(in crate::console) fn name(relation: &str) -> String {
        format!("{}RelationManager", relation.studly())
    }

    /// The relation manager, from the template `relation-manager.rs.stub`.
    pub(in crate::console) fn render(&self, project: &Project) -> String {
        let related = &self.related.name;
        let skip: Vec<&str> = self.filled.iter().map(String::as_str).collect();
        let mut body = Body::new(self.related, self.related_module, self.relations, &skip, self.table);
        body.uses.add(self.owner_module, self.owner);
        let title = self.related.title_column();

        let mut actions = String::new();
        // Attaching searches the records by their title, so a model without one can't attach.
        if self.many && title.is_some() {
            for item in [
                "Actions",
                "AttachAction",
                "BulkActions",
                "CreateAction",
                "DetachAction",
                "DetachBulkAction",
                "EditAction",
            ] {
                body.uses.add("halogen::action", item);
            }
            body.uses.add("halogen::relation_manager", "HeaderActions");
            actions = format!("\n{}", project.render("relation-manager.links.rs.stub", &[]));
        }

        let mut args = format!("relationship = {}::{}", self.owner, self.relation);
        if let Some(title) = title {
            args += &format!(", record_title_attribute = {related}::{title}");
        }
        project.render(
            "relation-manager.rs.stub",
            &[
                ("uses", &body.uses.lines()),
                ("arguments", &args),
                ("manager", &Self::name(self.relation)),
                ("model", related),
                ("form", &body.form()),
                ("table", &body.table()),
                ("actions", &actions),
            ],
        )
    }
}

/// A form's fields and a table's columns and filters, generated from a model's fields, and what they
/// import.
struct Body {
    uses: Uses,
    fields: Vec<String>,
    columns: Vec<String>,
    filters: Vec<String>,
}

impl Body {
    /// The fields, columns and filters of `model`'s fields, other than those `skip` names, sized and
    /// checked by the model's `table` when it was read.
    fn new(model: &Model, module: &str, relations: &[Relation], skip: &[&str], table: Option<&Table>) -> Self {
        let mut uses = Uses::default();
        uses.add(FORM, "Form");
        uses.add(TABLE, "Table");
        uses.add(module, &model.name);
        let mut body = Self {
            uses,
            fields: Vec::new(),
            columns: Vec::new(),
            filters: Vec::new(),
        };
        body.fill(model, relations, skip, table.unwrap_or(&Table::default()));
        body
    }

    fn fill(&mut self, model: &Model, relations: &[Relation], skip: &[&str], table: &Table) {
        let model_name = &model.name;
        for field in model.fields.iter().filter(|f| {
            (!f.hidden || f.kind == Kind::PasswordHash)
                && f.relation.is_none()
                && f.name != "deleted_at"
                && !skip.contains(&f.name.as_str())
        }) {
            let name = &field.name;
            let column = format!("{model_name}::{name}");
            // A checkbox always sends its state.
            let required = if field.nullable || field.has_default || field.kind == Kind::Boolean {
                ""
            } else {
                ".required()"
            };
            let writable = !MANAGED.contains(&name.as_str());
            if field.kind == Kind::PasswordHash {
                // A create can't leave a required password out, so the form asks for one there.
                let required = if required.is_empty() {
                    ""
                } else {
                    self.uses.add(FORM, "Operation");
                    ".required_on(Operation::Create)"
                };
                self.uses.add(FORM, "TextInput");
                self.fields
                    .push(format!("TextInput::new({column}).password().revealable(){required}"));
            } else if let Some(relation) = relations.iter().find(|relation| &relation.column == name) {
                self.relationship(model_name, relation, field.kind, required);
            } else if field.kind == Kind::OtherList {
                if let Some(enumeration) = field.enumeration.as_ref().filter(|enumeration| enumeration.has_options) {
                    self.enum_list(enumeration, &column);
                }
            } else if let Some(enumeration) = &field.enumeration {
                self.enumeration(enumeration, &column, required, writable);
            } else if writable && field.kind == Kind::Text && table.is_long_text(name) {
                // Long text reads badly in a list, so only the form has it.
                self.uses.add(FORM, "Textarea");
                self.fields.push(format!("Textarea::new({column}){required}"));
            } else {
                let mut checks = String::new();
                if let Some(length) = table.max_length(name).filter(|_| field.kind == Kind::Text) {
                    checks += &format!(".max_length({length})");
                }
                if field.kind == Kind::Boolean && table.is_checked(name) {
                    checks += ".default(true)";
                }
                if table.is_unique(name) && matches!(field.kind, Kind::Text | Kind::Integer | Kind::Float) {
                    checks += ".unique()";
                }
                self.column(
                    field.kind,
                    field.nullable,
                    name,
                    &column,
                    &format!("{required}{checks}"),
                    writable,
                );
            }
        }
    }

    /// Checkboxes of the enum's options, or past a handful, a select of several of them. The list
    /// shows neither, since a badge of the list's values would show their serde names.
    fn enum_list(&mut self, enumeration: &Enum, column: &str) {
        if enumeration.variants.len() <= CHECKBOXES {
            self.uses.add(FORM, "CheckboxList");
            self.fields.push(format!("CheckboxList::new({column}).enum_options()"));
        } else {
            self.uses.add(FORM, "Select");
            self.fields
                .push(format!("Select::new({column}).multiple().enum_options()"));
        }
    }

    /// A select of the related model's records, which writes the key, and a column and a filter through
    /// the relation. Without a resource of the related model, a text input takes a key of `kind`.
    fn relationship(&mut self, model: &str, relation: &Relation, kind: Kind, required: &str) {
        let Relation {
            name,
            column,
            model: related,
            module,
            title,
            is_listed,
        } = relation;
        let label = label_for(name);
        self.uses.add(module, related);
        if *is_listed {
            self.uses.add(FORM, "Select");
            self.fields.push(format!("{}{required}", relation.select(model)));
            self.uses.add(TABLE, "SelectFilter");
            self.filters.push(relation.filter(model));
        } else if matches!(kind, Kind::Integer | Kind::Text) {
            self.uses.add(FORM, "TextInput");
            self.fields.push(format!("TextInput::new({model}::{column}){required}"));
        }
        self.uses.add(TABLE, "TextColumn");
        self.columns.push(format!(
            "TextColumn::relationship({model}::{name}, {related}::{title}).label(\"{label}\")"
        ));
    }

    /// A select of the enum's variants, a badge with their labels, and a filter of them.
    fn enumeration(&mut self, enumeration: &Enum, column: &str, required: &str, writable: bool) {
        let Enum {
            name,
            module,
            variants,
            has_options,
        } = enumeration;
        // `enum_options` and `enum_labels` read the enum from the column's type.
        if !has_options {
            self.uses.add(module, name);
        }
        let (options, labels) = if *has_options {
            ("enum_options()".to_owned(), "enum_labels()".to_owned())
        } else {
            let pairs: Vec<String> = variants
                .iter()
                .map(|variant| format!("({name}::{variant}, \"{}\")", label_for(&variant.snake())))
                .collect();
            let pairs = pairs.join(", ");
            (format!("options([{pairs}])"), format!("labels([{pairs}])"))
        };
        if writable {
            self.uses.add(FORM, "Select");
            self.fields.push(format!("Select::new({column}).{options}{required}"));
        }
        self.uses.add(TABLE, "SelectFilter");
        self.uses.add(TABLE, "TextColumn");
        self.columns
            .push(format!("TextColumn::new({column}).badge().{labels}.sortable()"));
        self.filters.push(format!("SelectFilter::new({column}).{options}"));
    }

    /// The field, column and filter of a column of `kind`, which the form writes when `writable`.
    fn column(&mut self, kind: Kind, nullable: bool, name: &str, column: &str, required: &str, writable: bool) {
        let Self {
            uses,
            fields,
            columns,
            filters,
        } = self;
        match kind {
            Kind::Text => {
                let email = if name == "email" { ".email()" } else { "" };
                uses.add(TABLE, "TextColumn");
                if writable {
                    uses.add(FORM, "TextInput");
                    fields.push(format!("TextInput::new({column}){email}{required}"));
                }
                columns.push(format!("TextColumn::new({column}).sortable().searchable()"));
            }
            Kind::Boolean if !nullable => {
                uses.add(TABLE, "IconColumn");
                uses.add(TABLE, "TernaryFilter");
                if writable {
                    uses.add(FORM, "Checkbox");
                    fields.push(format!("Checkbox::new({column}){required}"));
                }
                columns.push(format!("IconColumn::new({column}).boolean()"));
                filters.push(format!("TernaryFilter::new({column})"));
            }
            Kind::Timestamp | Kind::Date => {
                let date_format = if kind == Kind::Date { "date" } else { "date_time" };
                let toggleable = if writable { "" } else { ".toggleable()" };
                if writable {
                    uses.add(FORM, "DateTimePicker");
                    fields.push(format!("DateTimePicker::new({column}){required}"));
                }
                uses.add(TABLE, "TextColumn");
                columns.push(format!(
                    "TextColumn::new({column}).{date_format}().sortable(){toggleable}"
                ));
            }
            Kind::Integer if name == "id" => {
                uses.add(TABLE, "TextColumn");
                columns.push(format!("TextColumn::new({column}).label(\"ID\").sortable()"));
            }
            Kind::Integer | Kind::Float => {
                let decimal_places = if kind == Kind::Integer { 0 } else { 2 };
                if writable {
                    uses.add(FORM, "TextInput");
                    fields.push(format!("TextInput::new({column}){required}"));
                }
                uses.add(TABLE, "TextColumn");
                columns.push(format!(
                    "TextColumn::new({column}).numeric({decimal_places}).sortable()"
                ));
            }
            Kind::Time => {
                if writable {
                    uses.add(FORM, "TimePicker");
                    fields.push(format!("TimePicker::new({column}){required}"));
                }
                uses.add(TABLE, "TextColumn");
                columns.push(format!("TextColumn::new({column}).sortable()"));
            }
            Kind::List => {
                if writable {
                    uses.add(FORM, "TagsInput");
                    fields.push(format!("TagsInput::new({column})"));
                }
                uses.add(TABLE, "TextColumn");
                columns.push(format!("TextColumn::new({column}).badge()"));
            }
            Kind::TextMap if writable => {
                uses.add(FORM, "KeyValue");
                fields.push(format!("KeyValue::new({column})"));
            }
            Kind::Document if writable && PROSE.contains(&name) => {
                uses.add(FORM, "RichEditor");
                fields.push(format!("RichEditor::new({column})"));
            }
            _ => {}
        }
    }

    /// The body of `fn form`.
    fn form(&self) -> String {
        match self.fields.len() {
            0 => "form".to_owned(),
            1..=MAX_TUPLE => format!("form.components({})", list(&self.fields, 12)),
            _ => format!("form{}", calls("components", &self.fields)),
        }
    }

    /// The body of `fn table`.
    fn table(&self) -> String {
        format!(
            "table{}{}",
            calls("columns", &self.columns),
            calls("filters", &self.filters)
        )
    }
}

/// A resource's `fn relation_managers`, which adds `managers`.
pub(in crate::console) fn relation_managers_method<S: AsRef<str>>(project: &Project, managers: &[S]) -> String {
    let adds: String = managers
        .iter()
        .map(|manager| format!(".add::<{}>()", manager.as_ref()))
        .collect();
    project.render("resource.relation-managers.rs.stub", &[("managers", &adds)])
}

/// A resource's `fn export` over `model`: the table's columns as a CSV file, or with `xlsx`, an Excel workbook.
pub(in crate::console) fn export_method(project: &Project, model: &str, xlsx: bool) -> String {
    let (file, delivery, formats) = if xlsx {
        (
            "an Excel workbook",
            "which the queue writes and a notification links to",
            ".formats(Xlsx)",
        )
    } else {
        ("a CSV file", "streamed as it is written", "")
    };
    project.render(
        "resource.export.rs.stub",
        &[
            ("file", file),
            ("delivery", delivery),
            ("model", model),
            ("formats", formats),
        ],
    )
}

/// A column that an import writes through the form: its name, the related model's column that
/// looks a relationship's record up, as `Category::name`, and whether a file must map it.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::console) struct ImportedColumn {
    pub name: String,
    pub related: Option<String>,
    pub required: bool,
}

/// A resource's `fn import` over `model`, of `columns`.
pub(in crate::console) fn import_method(project: &Project, model: &str, columns: &[ImportedColumn]) -> String {
    let columns: String = columns
        .iter()
        .map(|column| {
            let name = &column.name;
            let required = if column.required { ".required_mapping()" } else { "" };
            match &column.related {
                Some(related) => {
                    format!("\n            ImportColumn::relationship({model}::{name}, {related}){required},")
                }
                None => format!("\n            ImportColumn::new({model}::{name}){required},"),
            }
        })
        .collect();
    project.render(
        "resource.import.rs.stub",
        &[("model", model), ("columns", &format!("{columns}\n        "))],
    )
}

/// A policy of the model's records, and with `view`, of their View page, which lets every panel user or nobody manage
/// them.
pub(in crate::console) fn policy(
    project: &Project,
    model: &str,
    model_module: &str,
    user_module: &str,
    view: bool,
    allowed: bool,
) -> String {
    let mut uses = Uses::default();
    uses.add(model_module, model);
    uses.add(user_module, "User");
    let view = if view {
        format!("\n{}", view_method(project, model, allowed))
    } else {
        String::new()
    };
    let records = label_for(&model.plural().snake()).to_lowercase();
    let summary = if allowed {
        format!("Lets every user who may open the panel manage {records}. Narrow it to your rules.")
    } else {
        format!("Refuses everyone. Say who may view, create, update and delete {records}.")
    };
    project.render(
        "policy.rs.stub",
        &[
            ("uses", &uses.lines()),
            ("policy", &format!("{model}Policy")),
            ("summary", &summary),
            ("allowed", &allowed.to_string()),
            ("model", model),
            ("view", &view),
        ],
    )
}

/// The policy method that authorizes a resource's View page, which the resource asks in place of
/// `update` once the policy has it.
pub(in crate::console) fn view_method(project: &Project, model: &str, allowed: bool) -> String {
    project.render(
        "policy.view.rs.stub",
        &[("model", model), ("allowed", &allowed.to_string())],
    )
}

/// The modules of the builders that the generated code imports.
const FORM: &str = "halogen::form";
const TABLE: &str = "halogen::table";

/// The largest tuple of fields, columns or filters that the builders take.
const MAX_TUPLE: usize = 16;

/// The most options of a list of enums that checkboxes show, past which a multiple select does.
const CHECKBOXES: usize = 6;

/// `.method(..)` on its own line, repeated for each `MAX_TUPLE` items, since each call adds to
/// the ones before it.
fn calls(method: &str, items: &[String]) -> String {
    items
        .chunks(MAX_TUPLE)
        .map(|chunk| format!("\n            .{method}({})", list(chunk, 16)))
        .collect()
}

/// The items as an array when there is one, and a tuple of them otherwise, whose types may differ,
/// with one item per line, indented by `indent` spaces.
fn list(items: &[String], indent: usize) -> String {
    if let [item] = items {
        return format!("[{item}]");
    }
    let pad = " ".repeat(indent);
    let close = " ".repeat(indent - 4);
    let lines: String = items.iter().map(|item| format!("{pad}{item},\n")).collect();
    format!("(\n{lines}{close})")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::console::scratch::Scratch;

    const TAG: &str = "
        #[model]
        pub struct Tag {
            pub id: i64,
            pub user_id: i64,
            pub name: String,
            pub description: Option<String>,
            #[default]
            pub featured: bool,
            pub published_at: Option<Timestamp>,
            #[serde(skip)]
            pub secret: PasswordHash,
            pub created_at: Timestamp,
            pub updated_at: Timestamp,
            #[belongs_to]
            pub user: BelongsTo<User>,
        }
    ";

    /// The resource from Halogen's own templates.
    fn render(resource: &Resource) -> String {
        resource.render(&Scratch::new(&[]).project())
    }

    fn relations() -> Vec<Relation> {
        vec![Relation {
            name: "user".into(),
            column: "user_id".into(),
            model: "User".into(),
            module: "crate::models".into(),
            title: "name".into(),
            is_listed: true,
        }]
    }

    #[test]
    fn generates_fields_columns_and_filters_from_the_model() {
        let model = Model::parse(TAG, "Tag").unwrap();
        let relations = relations();
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::models",
            table: None,
            relations: &relations,
            record_title_attribute: None,
            simple: false,
            manager_module: "crate::admin::relation_managers",
            managers: &["PostsRelationManager".to_owned()],
        };
        let expected = r#"use halogen::form::{Checkbox, DateTimePicker, Form, Operation, Select, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};

use crate::admin::relation_managers::PostsRelationManager;
use crate::models::{Tag, TagPolicy, User};

#[halogen::resource(
    model = Tag,
    policy = TagPolicy,
    record_title_attribute = Tag::name,
    globally_searchable_attributes = [Tag::name]
)]
impl halogen::ResourceHooks for TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            Select::relationship(Tag::user_id, User::name).label("User").required(),
            TextInput::new(Tag::name).required(),
            TextInput::new(Tag::description),
            Checkbox::new(Tag::featured),
            DateTimePicker::new(Tag::published_at),
            TextInput::new(Tag::secret).password().revealable().required_on(Operation::Create),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table
            .columns((
                TextColumn::new(Tag::id).label("ID").sortable(),
                TextColumn::relationship(Tag::user, User::name).label("User"),
                TextColumn::new(Tag::name).sortable().searchable(),
                TextColumn::new(Tag::description).sortable().searchable(),
                IconColumn::new(Tag::featured).boolean(),
                TextColumn::new(Tag::published_at).date_time().sortable(),
                TextColumn::new(Tag::created_at).date_time().sortable().toggleable(),
                TextColumn::new(Tag::updated_at).date_time().sortable().toggleable(),
            ))
            .filters((
                SelectFilter::relationship(Tag::user, User::name).label("User"),
                TernaryFilter::new(Tag::featured),
            ))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<PostsRelationManager>()
    }
}
"#;
        assert_eq!(render(&resource), expected);
    }

    #[test]
    fn numbers_times_and_lists_get_their_fields_and_columns() {
        let model = Model::parse(
            "struct Event { id: i64, seats: i32, price: Option<f64>, doors_open: Time, topics: Json<Vec<String>> }",
            "Event",
        )
        .unwrap();
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::models",
            table: None,
            relations: &[],
            record_title_attribute: None,
            simple: false,
            manager_module: "crate::admin::relation_managers",
            managers: &[],
        };
        let code = render(&resource);
        assert!(
            code.contains("use halogen::form::{Form, TagsInput, TextInput, TimePicker};"),
            "{code}"
        );
        for line in [
            "TextInput::new(Event::seats).required(),",
            "TextInput::new(Event::price),",
            "TimePicker::new(Event::doors_open).required(),",
            "TagsInput::new(Event::topics),",
            "TextColumn::new(Event::seats).numeric(0).sortable(),",
            "TextColumn::new(Event::price).numeric(2).sortable(),",
            "TextColumn::new(Event::doors_open).sortable(),",
            "TextColumn::new(Event::topics).badge(),",
        ] {
            assert!(code.contains(line), "{line} in {code}");
        }
    }

    #[test]
    fn enums_become_selects_badges_and_filters() {
        let mut model = Model::parse(
            "struct Ticket { id: i64, status: Status, #[default] priority: Priority, kind: Option<Kind> }",
            "Ticket",
        )
        .unwrap();
        for (field, name, has_options) in [(1, "Status", true), (2, "Priority", false), (3, "Kind", true)] {
            model.fields[field].enumeration = Some(Enum {
                name: name.to_owned(),
                module: "crate::models".to_owned(),
                variants: vec!["Low".to_owned(), "InReview".to_owned()],
                has_options,
            });
        }
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::models",
            table: None,
            relations: &[],
            record_title_attribute: None,
            simple: false,
            manager_module: "crate::admin::relation_managers",
            managers: &[],
        };
        let code = render(&resource);
        assert!(
            code.contains("use crate::models::{Priority, Ticket, TicketPolicy};"),
            "{code}"
        );
        for line in [
            "Select::new(Ticket::status).enum_options().required(),",
            "Select::new(Ticket::priority).options([(Priority::Low, \"Low\"), (Priority::InReview, \"In review\")]),",
            "Select::new(Ticket::kind).enum_options(),",
            "TextColumn::new(Ticket::status).badge().enum_labels().sortable(),",
            "TextColumn::new(Ticket::priority).badge().labels([(Priority::Low, \"Low\"), (Priority::InReview, \"In \
             review\")]).sortable(),",
            "SelectFilter::new(Ticket::kind).enum_options(),",
        ] {
            assert!(code.contains(line), "{line} in {code}");
        }
    }

    #[test]
    fn lists_of_enums_maps_and_documents_get_their_fields_without_columns() {
        let mut model = Model::parse(
            "struct Venue { id: i64, #[default] amenities: Json<Vec<Amenity>>, #[default] audiences: \
             Json<Vec<Audience>>, #[default] details: Json<BTreeMap<String, String>>, description: Option<Value>, \
             location: Option<Value> }",
            "Venue",
        )
        .unwrap();
        for (field, name, variants) in [(1, "Amenity", 4), (2, "Audience", 7)] {
            model.fields[field].enumeration = Some(Enum {
                name: name.to_owned(),
                module: "crate::models".to_owned(),
                variants: (0..variants).map(|variant| format!("V{variant}")).collect(),
                has_options: true,
            });
        }
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::models",
            table: None,
            relations: &[],
            record_title_attribute: None,
            simple: false,
            manager_module: "crate::admin::relation_managers",
            managers: &[],
        };
        let code = render(&resource);
        assert!(
            code.contains("use halogen::form::{CheckboxList, Form, KeyValue, RichEditor, Select};"),
            "{code}"
        );
        assert!(code.contains("use crate::models::{Venue, VenuePolicy};"), "{code}");
        for line in [
            "CheckboxList::new(Venue::amenities).enum_options(),",
            "Select::new(Venue::audiences).multiple().enum_options(),",
            "KeyValue::new(Venue::details),",
            "RichEditor::new(Venue::description),",
        ] {
            assert!(code.contains(line), "{line} in {code}");
        }
        for name in ["amenities", "audiences", "details", "description", "location"] {
            assert!(
                !code.contains(&format!("Column::new(Venue::{name})")),
                "{name} in {code}"
            );
        }
        assert!(!code.contains("Venue::location"), "{code}");
    }

    #[test]
    fn the_table_gives_lengths_unique_checks_and_textareas() {
        let model = Model::parse(
            "struct Tag { id: i64, name: String, email: String, code: Option<String>, rank: i32, notes: String, \
             #[default] listed: bool, #[default] pinned: bool }",
            "Tag",
        )
        .unwrap();
        let table = Table {
            types: BTreeMap::from([
                ("name".to_owned(), "varchar(60)".to_owned()),
                ("email".to_owned(), "character varying(255)".to_owned()),
                ("code".to_owned(), "varchar".to_owned()),
                ("rank".to_owned(), "integer".to_owned()),
                ("notes".to_owned(), "text".to_owned()),
            ]),
            unique: ["email".to_owned(), "rank".to_owned(), "id".to_owned()].into(),
            checked: ["listed".to_owned()].into(),
        };
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::models",
            table: Some(&table),
            relations: &[],
            record_title_attribute: None,
            simple: false,
            manager_module: "crate::admin::relation_managers",
            managers: &[],
        };
        let code = render(&resource);
        for line in [
            "TextInput::new(Tag::name).required().max_length(60),",
            "TextInput::new(Tag::email).email().required().max_length(255).unique(),",
            "TextInput::new(Tag::code),",
            "TextInput::new(Tag::rank).required().unique(),",
            "Textarea::new(Tag::notes).required(),",
            "Checkbox::new(Tag::listed).default(true),",
            "Checkbox::new(Tag::pinned),",
            "TextColumn::new(Tag::id).label(\"ID\").sortable(),",
        ] {
            assert!(code.contains(line), "{line} in {code}");
        }
        assert!(!code.contains("TextColumn::new(Tag::notes)"), "{code}");
    }

    #[test]
    fn a_model_with_no_column_to_show_gets_an_empty_form_and_table() {
        let model = Model::parse("struct Tag { rank: Json<i64> }", "Tag").unwrap();
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::policies",
            table: None,
            relations: &[],
            record_title_attribute: None,
            simple: false,
            manager_module: "crate::admin::relation_managers",
            managers: &[],
        };
        let expected = "use halogen::form::Form;
use halogen::table::Table;

use crate::models::Tag;
use crate::policies::TagPolicy;

#[halogen::resource(model = Tag, policy = TagPolicy)]
impl halogen::ResourceHooks for TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table
    }
}
";
        assert_eq!(render(&resource), expected);
    }

    #[test]
    fn long_lists_are_split_into_tuples_the_builders_take() {
        let fields: String = (1..=20).map(|i| format!("pub flag_{i:02}: bool, ")).collect();
        let model = Model::parse(&format!("struct Tag {{ {fields} }}"), "Tag").unwrap();
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::models",
            table: None,
            relations: &[],
            record_title_attribute: None,
            simple: false,
            manager_module: "crate::admin::relation_managers",
            managers: &[],
        };
        let code = render(&resource);
        for (call, tuples) in [
            ("form\n            .components((", 1),
            (".components((", 2),
            (".columns((", 2),
            (".filters((", 2),
        ] {
            assert_eq!(code.matches(call).count(), tuples, "{call} in {code}");
        }
        let first = code.find(".columns((").unwrap();
        let second = code[first + 1..].find(".columns((").unwrap() + first + 1;
        assert_eq!(code[first..second].matches("IconColumn::new").count(), MAX_TUPLE);
        assert!(code.contains("Checkbox::new(Tag::flag_16),\n            ))"));
    }

    #[test]
    fn one_item_is_an_array() {
        assert_eq!(
            calls("columns", &["TextColumn::new(Tag::id)".to_owned()]),
            "\n            .columns([TextColumn::new(Tag::id)])"
        );
    }

    #[test]
    fn an_export_writes_the_tables_columns() {
        assert_eq!(
            export_method(&Scratch::new(&[]).project(), "Post", false),
            "    /// The list as a CSV file of the table's columns, streamed as it is written.
    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action
    }
"
        );
        assert_eq!(
            export_method(&Scratch::new(&[]).project(), "Post", true),
            "    /// The list as an Excel workbook of the table's columns, which the queue writes and a notification links to.
    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action.formats(Xlsx)
    }
"
        );
    }

    #[test]
    fn an_import_maps_the_required_columns_and_looks_relationships_up() {
        let columns = [
            ImportedColumn {
                name: "title".into(),
                related: None,
                required: true,
            },
            ImportedColumn {
                name: "category_id".into(),
                related: Some("Category::name".into()),
                required: false,
            },
        ];
        assert_eq!(
            import_method(&Scratch::new(&[]).project(), "Post", &columns),
            "    /// Rows of a CSV file, each written through the form as the create page writes it.
    fn import(action: ImportAction<Post>) -> ImportAction<Post> {
        action.columns([
            ImportColumn::new(Post::title).required_mapping(),
            ImportColumn::relationship(Post::category_id, Category::name),
        ])
    }
"
        );
    }

    #[test]
    fn the_policy_of_the_user_model_names_it_once() {
        let policy = policy(
            &Scratch::new(&[]).project(),
            "User",
            "crate::models",
            "crate::models",
            false,
            true,
        );
        assert!(policy.contains("use crate::models::User;\n"));
        assert!(policy.contains("manage users."));
        assert!(policy.contains("pub fn delete(_user: &User, _record: &User) -> bool"));
        assert!(!policy.contains("fn view("));
    }

    #[test]
    fn a_view_page_of_its_own_names_its_title_and_the_policys_view() {
        let model = Model::parse("struct Tag { id: i64, name: String, code: String }", "Tag").unwrap();
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::models",
            table: None,
            relations: &[],
            record_title_attribute: Some("code"),
            simple: false,
            manager_module: "crate::admin::relation_managers",
            managers: &[],
        };
        assert!(
            render(&resource).contains(
                "    record_title_attribute = Tag::code,\n    globally_searchable_attributes = [Tag::code]\n)]"
            )
        );
        assert!(
            policy(
                &Scratch::new(&[]).project(),
                "Tag",
                "crate::models",
                "crate::models",
                true,
                true
            )
            .ends_with("    }\n\n    pub fn view(_user: &User, _record: &Tag) -> bool {\n        true\n    }\n}\n")
        );
    }
}
