//! The source of a generated resource, policy, export and import.

use std::collections::{BTreeMap, BTreeSet};

use laravel::str::Str;

use super::model::{Enum, Kind, Model, PROSE, Table};
use super::stubs::render;
use crate::model_column::label_for;

/// A `#[belongs_to]` relation of a model, as `user` with its key in `user_id`, which a
/// relationship select writes and a relationship filter constrains.
#[derive(Debug)]
pub(super) struct Relation {
    /// The relation, such as `user`.
    pub name: String,
    /// The model's column that holds the related record's key, such as `user_id`.
    pub column: String,
    pub model: String,
    /// The module that imports the model, such as `crate::models`.
    pub module: String,
    /// The related model's text column that labels its records.
    pub title: String,
}

/// What the resource is generated from.
pub(super) struct Resource<'a> {
    pub model: &'a Model,
    /// The module that imports the model, such as `crate::models`.
    pub module: &'a str,
    /// The module that exports the policy, such as `crate::policies`.
    pub policy_module: &'a str,
    /// Whether to choose the fields and columns from the model's fields.
    pub generate: bool,
    /// The model's table as its database has it, which sizes and checks the generated fields.
    pub table: Option<&'a Table>,
    pub relations: &'a [Relation],
    /// The column that labels the records, or else the model's [`title_column`](Model::title_column).
    pub record_title_attribute: Option<&'a str>,
    /// Whether the policy's `view` authorizes the View page, rather than `update`.
    pub view: bool,
    /// Whether the list creates and edits the records in modals, with no create or edit page.
    pub simple: bool,
    /// The relation managers of the model's relations, such as `PostsRelationManager`.
    pub managers: &'a [String],
}

/// The columns that the model fills in itself, which a form never writes.
pub(super) const MANAGED: [&str; 4] = ["id", "created_at", "updated_at", "deleted_at"];

impl Resource<'_> {
    /// The resource, from `stub`, the template `resource.rs.stub`.
    pub(super) fn render(&self, stub: &str) -> String {
        let model = &self.model.name;
        let policy = format!("{model}Policy");
        let mut body = Body::new(self.model, self.module, self.relations, self.generate, &[], self.table);
        body.uses(self.policy_module, &policy);

        let mut args = format!("model = {model}, policy = {policy}");
        if let Some(title) = self.record_title_attribute.or_else(|| self.model.title_column()) {
            args += &format!(", record_title_attribute = {model}::{title}");
        }
        if self.view {
            args += ", view = true";
        }
        if self.simple {
            args += ", simple";
        }
        let managers = match self.managers {
            [] => String::new(),
            managers => {
                body.uses("halogen::relation_manager", "RelationManagers");
                for manager in managers {
                    body.uses("crate::admin::relation_managers", manager);
                }
                let adds: String = managers.iter().map(|manager| format!(".add::<{manager}>()")).collect();
                format!(
                    "\n    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {{\n        \
                     managers{adds}\n    }}\n"
                )
            }
        };
        render(
            stub,
            &[
                ("uses", &body.uses_lines()),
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
pub(super) struct RelationManager<'a> {
    pub owner: &'a str,
    /// The modules that import the owner and the related model, such as `crate::models`.
    pub owner_module: &'a str,
    pub related_module: &'a str,
    pub relation: &'a str,
    pub related: &'a Model,
    /// Whether the relation is a `#[belongs_to_many]`, whose records the manager attaches and detaches.
    pub many: bool,
    /// The related model's column that holds the owner's key, which the relation fills in, so the
    /// form leaves it out.
    pub foreign_key: Option<&'a str>,
    /// Whether to choose the fields and columns from the related model's fields.
    pub generate: bool,
    pub relations: &'a [Relation],
    /// The related model's table, when `--generate` could read it.
    pub table: Option<&'a Table>,
}

impl RelationManager<'_> {
    /// The manager's type: `PostsRelationManager` for `posts`.
    pub(super) fn name(relation: &str) -> String {
        format!("{}RelationManager", relation.studly())
    }

    /// The relation manager, from `stub`, the template `relation-manager.rs.stub`.
    pub(super) fn render(&self, stub: &str) -> String {
        let related = &self.related.name;
        let skip: Vec<&str> = self.foreign_key.into_iter().collect();
        let mut body = Body::new(
            self.related,
            self.related_module,
            self.relations,
            self.generate,
            &skip,
            self.table,
        );
        body.uses(self.owner_module, self.owner);
        let title = self.related.title_column();
        // Attaching searches the records by their title, so a model without one can't attach.
        let links = self.many && title.is_some();

        let actions = match links {
            true => {
                for item in [
                    "Actions",
                    "AttachAction",
                    "BulkActions",
                    "CreateAction",
                    "DetachAction",
                    "DetachBulkAction",
                    "EditAction",
                ] {
                    body.uses("halogen::action", item);
                }
                body.uses("halogen::relation_manager", "HeaderActions");
                "\n    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<CreateAction>().add::<AttachAction>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DetachAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DetachBulkAction>()
    }
"
            }
            false => "",
        };

        let mut args = format!("relationship = {}::{}", self.owner, self.relation);
        if let Some(title) = title {
            args += &format!(", record_title_attribute = {related}::{title}");
        }
        render(
            stub,
            &[
                ("uses", &body.uses_lines()),
                ("arguments", &args),
                ("manager", &Self::name(self.relation)),
                ("model", related),
                ("form", &body.form()),
                ("table", &body.table()),
                ("actions", actions),
            ],
        )
    }
}

/// A form's fields and a table's columns and filters, generated from a model's fields, and what they
/// import.
struct Body {
    form_imports: BTreeSet<&'static str>,
    table_imports: BTreeSet<&'static str>,
    /// The application's items that the code names, by the module that imports them.
    crate_uses: BTreeMap<String, BTreeSet<String>>,
    fields: Vec<String>,
    columns: Vec<String>,
    filters: Vec<String>,
}

impl Body {
    /// The fields, columns and filters of `model`'s fields, with `generate`, other than those `skip`
    /// names, sized and checked by the model's `table` when it was read; without `generate`, none.
    fn new(
        model: &Model,
        module: &str,
        relations: &[Relation],
        generate: bool,
        skip: &[&str],
        table: Option<&Table>,
    ) -> Self {
        let mut body = Self {
            form_imports: BTreeSet::from(["Form"]),
            table_imports: BTreeSet::from(["Table"]),
            crate_uses: BTreeMap::from([(module.to_owned(), BTreeSet::from([model.name.clone()]))]),
            fields: Vec::new(),
            columns: Vec::new(),
            filters: Vec::new(),
        };
        if generate {
            body.generate(model, relations, skip, table.unwrap_or(&Table::default()));
        }
        body
    }

    fn generate(&mut self, model: &Model, relations: &[Relation], skip: &[&str], table: &Table) {
        let model_name = &model.name;
        for field in model.fields.iter().filter(|f| {
            (!f.hidden || f.kind == Kind::PasswordHash)
                && f.relation.is_none()
                && f.name != "deleted_at"
                && !skip.contains(&f.name.as_str())
        }) {
            let name = &field.name;
            let column = format!("{model_name}::{name}");
            let required = if field.nullable || field.has_default {
                ""
            } else {
                ".required()"
            };
            let writable = !MANAGED.contains(&name.as_str());
            if field.kind == Kind::PasswordHash {
                // A create can't leave a required password out, so the form asks for one there.
                let required = match required.is_empty() {
                    true => "",
                    false => {
                        self.form_imports.insert("Operation");
                        ".required_on(Operation::Create)"
                    }
                };
                self.form_imports.insert("TextInput");
                self.fields
                    .push(format!("TextInput::new({column}).password().revealable(){required}"));
            } else if let Some(relation) = relations.iter().find(|relation| &relation.column == name) {
                self.relationship(model_name, relation, &column, required);
            } else if field.kind == Kind::OtherList {
                if let Some(enumeration) = field.enumeration.as_ref().filter(|enumeration| enumeration.has_options) {
                    self.enum_list(enumeration, &column);
                }
            } else if let Some(enumeration) = &field.enumeration {
                self.enumeration(enumeration, &column, required, writable);
            } else if writable && field.kind == Kind::Text && table.is_long_text(name) {
                // Long text reads badly in a list, so only the form has it.
                self.form_imports.insert("Textarea");
                self.fields.push(format!("Textarea::new({column}){required}"));
            } else {
                let mut checks = String::new();
                if let Some(length) = table.max_length(name).filter(|_| field.kind == Kind::Text) {
                    checks += &format!(".max_length({length})");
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
        match enumeration.variants.len() {
            0..=CHECKBOXES => {
                self.form_imports.insert("CheckboxList");
                self.fields.push(format!("CheckboxList::new({column}).enum_options()"));
            }
            _ => {
                self.form_imports.insert("Select");
                self.fields
                    .push(format!("Select::new({column}).multiple().enum_options()"));
            }
        }
    }

    /// A select of the related model's records, which writes the key, and a filter through the
    /// relation.
    fn relationship(&mut self, model: &str, relation: &Relation, column: &str, required: &str) {
        let Relation {
            name,
            model: related,
            module,
            title,
            ..
        } = relation;
        let label = label_for(name);
        self.uses(module, related);
        self.form_imports.insert("Select");
        self.fields.push(format!(
            "Select::relationship({column}, {related}::{title}).label(\"{label}\"){required}"
        ));
        self.table_imports.insert("SelectFilter");
        self.filters.push(format!(
            "SelectFilter::relationship({model}::{name}, {related}::{title}).label(\"{label}\")"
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
        self.uses(module, name);
        let options = match has_options {
            true => {
                self.uses("halogen", "HasOptions");
                format!("{name}::options()")
            }
            false => {
                let pairs: Vec<String> = variants
                    .iter()
                    .map(|variant| format!("({name}::{variant}, \"{}\")", label_for(&variant.snake())))
                    .collect();
                format!("[{}]", pairs.join(", "))
            }
        };
        if writable {
            self.form_imports.insert("Select");
            self.fields.push(match has_options {
                true => format!("Select::new({column}).enum_options(){required}"),
                false => format!("Select::new({column}).options({options}){required}"),
            });
        }
        self.table_imports.extend(["SelectFilter", "TextColumn"]);
        self.columns.push(format!(
            "TextColumn::new({column}).badge().labels({options}).sortable()"
        ));
        self.filters
            .push(format!("SelectFilter::new({column}).options({options})"));
    }

    /// The field, column and filter of a column of `kind`, which the form writes when `writable`.
    fn column(&mut self, kind: Kind, nullable: bool, name: &str, column: &str, required: &str, writable: bool) {
        let Self {
            form_imports,
            table_imports,
            fields,
            columns,
            filters,
            ..
        } = self;
        match kind {
            Kind::Text => {
                let email = if name == "email" { ".email()" } else { "" };
                table_imports.insert("TextColumn");
                if writable {
                    form_imports.insert("TextInput");
                    fields.push(format!("TextInput::new({column}){email}{required}"));
                }
                columns.push(format!("TextColumn::new({column}).sortable().searchable()"));
            }
            Kind::Boolean if !nullable => {
                table_imports.extend(["IconColumn", "TernaryFilter"]);
                if writable {
                    form_imports.insert("Toggle");
                    fields.push(format!("Toggle::new({column})"));
                }
                columns.push(format!("IconColumn::new({column}).boolean()"));
                filters.push(format!("TernaryFilter::new({column})"));
            }
            Kind::Timestamp | Kind::Date => {
                let date_format = if kind == Kind::Date { "date" } else { "date_time" };
                let toggleable = if writable { "" } else { ".toggleable()" };
                if writable {
                    form_imports.insert("DateTimePicker");
                    fields.push(format!("DateTimePicker::new({column}){required}"));
                }
                table_imports.insert("TextColumn");
                columns.push(format!(
                    "TextColumn::new({column}).{date_format}().sortable(){toggleable}"
                ));
            }
            Kind::Integer if name == "id" => {
                table_imports.insert("TextColumn");
                columns.push(format!("TextColumn::new({column}).label(\"ID\").sortable()"));
            }
            Kind::Integer | Kind::Float => {
                let decimal_places = if kind == Kind::Integer { 0 } else { 2 };
                if writable {
                    form_imports.insert("TextInput");
                    fields.push(format!("TextInput::new({column}){required}"));
                }
                table_imports.insert("TextColumn");
                columns.push(format!(
                    "TextColumn::new({column}).numeric({decimal_places}).sortable()"
                ));
            }
            Kind::Time => {
                if writable {
                    form_imports.insert("TimePicker");
                    fields.push(format!("TimePicker::new({column}){required}"));
                }
                table_imports.insert("TextColumn");
                columns.push(format!("TextColumn::new({column}).sortable()"));
            }
            Kind::List => {
                if writable {
                    form_imports.insert("TagsInput");
                    fields.push(format!("TagsInput::new({column})"));
                }
                table_imports.insert("TextColumn");
                columns.push(format!("TextColumn::new({column}).badge()"));
            }
            Kind::TextMap if writable => {
                form_imports.insert("KeyValue");
                fields.push(format!("KeyValue::new({column})"));
            }
            Kind::Document if writable && PROSE.contains(&name) => {
                form_imports.insert("RichEditor");
                fields.push(format!("RichEditor::new({column})"));
            }
            _ => {}
        }
    }

    /// Imports `item` from `module`.
    fn uses(&mut self, module: &str, item: &str) {
        self.crate_uses
            .entry(module.to_owned())
            .or_default()
            .insert(item.to_owned());
    }

    /// The `use` lines of Halogen's builders and items, then those of the application's items.
    fn uses_lines(&self) -> String {
        let mut others = BTreeMap::from([
            ("halogen::form", list(&self.form_imports)),
            ("halogen::table", list(&self.table_imports)),
        ]);
        let mut own = String::new();
        for (module, items) in &self.crate_uses {
            match module.starts_with("crate::") {
                true => own += &format!("use {module}::{};\n", list(items)),
                false => {
                    others.insert(module, list(items));
                }
            }
        }
        let others: String = others
            .iter()
            .map(|(module, items)| format!("use {module}::{items};\n"))
            .collect();
        format!("{others}\n{}", own.trim_end())
    }

    /// The body of `fn form`.
    fn form(&self) -> String {
        match self.fields.len() {
            0 => "form".to_owned(),
            1..=MAX_TUPLE => format!("form.components({})", tuple(&self.fields, 12)),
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

/// A resource's `fn export` over `model`: the table's columns, and the model's `columns` that the
/// table doesn't show, as a CSV file, or with `xlsx`, an Excel workbook.
pub(super) fn export_method(model: &str, columns: &[&str], xlsx: bool) -> String {
    let (file, delivery) = match xlsx {
        true => (
            "an Excel workbook",
            "which the queue writes and a notification links to",
        ),
        false => ("a CSV file", "streamed as it is written"),
    };
    let shown = match columns {
        [] => "the table's columns",
        _ => "the table's columns and the model's other columns",
    };
    let mut out = format!("    /// The list as {file} of {shown}, {delivery}.\n");
    out += &format!("    fn export(action: ExportAction<{model}>) -> ExportAction<{model}> {{\n        action");
    if !columns.is_empty() {
        // A tuple, which holds columns of several value types.
        out += "\n            .columns((\n";
        for column in columns {
            out += &format!("                ExportColumn::new({model}::{column}),\n");
        }
        out += "            ))";
    }
    if xlsx {
        out += "\n            .formats(Xlsx)";
    }
    out += "\n    }\n";
    out
}

/// A column that an import writes through the form: its name, the related model's column that
/// looks a relationship's record up, as `Category::name`, and whether a file must map it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ImportedColumn {
    pub name: String,
    pub related: Option<String>,
    pub required: bool,
}

/// A resource's `fn import` over `model`, of `columns`.
pub(super) fn import_method(model: &str, columns: &[ImportedColumn]) -> String {
    let mut out =
        "    /// Rows of a CSV file, each written through the form as the create page writes it.\n".to_owned();
    out += &format!(
        "    fn import(action: ImportAction<{model}>) -> ImportAction<{model}> {{\n        action.columns([\n"
    );
    for column in columns {
        let name = &column.name;
        let required = if column.required { ".required_mapping()" } else { "" };
        out += &match &column.related {
            Some(related) => format!("            ImportColumn::relationship({model}::{name}, {related}){required},\n"),
            None => format!("            ImportColumn::new({model}::{name}){required},\n"),
        };
    }
    out += "        ])\n    }\n";
    out
}

/// A policy that lets every panel user manage the model's records, and with `view`, view them.
pub(super) fn policy(stub: &str, model: &str, model_module: &str, user_module: &str, view: bool) -> String {
    let mut crate_uses: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    crate_uses.entry(model_module).or_default().insert(model);
    crate_uses.entry(user_module).or_default().insert("User");
    let uses: Vec<String> = crate_uses
        .iter()
        .map(|(module, items)| format!("use {module}::{};", list(items)))
        .collect();
    let view = match view {
        true => format!("\n{}", view_method(model)),
        false => String::new(),
    };
    render(
        stub,
        &[
            ("uses", &uses.join("\n")),
            ("policy", &format!("{model}Policy")),
            ("records", &label_for(&model.plural().snake()).to_lowercase()),
            ("model", model),
            ("view", &view),
        ],
    )
}

/// The policy method that authorizes a resource's View page with `view = true`.
pub(super) fn view_method(model: &str) -> String {
    format!("    pub fn view(_user: &User, _record: &{model}) -> bool {{\n        true\n    }}\n")
}

fn list<S: AsRef<str>>(items: &BTreeSet<S>) -> String {
    let items: Vec<&str> = items.iter().map(AsRef::as_ref).collect();
    match items.as_slice() {
        [one] => (*one).to_owned(),
        many => format!("{{{}}}", many.join(", ")),
    }
}

/// The largest tuple of fields, columns or filters that the builders take.
const MAX_TUPLE: usize = 16;

/// The most options of a list of enums that checkboxes show, past which a multiple select does.
const CHECKBOXES: usize = 6;

/// `.method((..))` on its own line, repeated for each `MAX_TUPLE` items, since each call adds to
/// the ones before it.
fn calls(method: &str, items: &[String]) -> String {
    items
        .chunks(MAX_TUPLE)
        .map(|chunk| format!("\n            .{method}({})", tuple(chunk, 16)))
        .collect()
}

/// A tuple with one item per line, indented by `indent` spaces.
fn tuple(items: &[String], indent: usize) -> String {
    let pad = " ".repeat(indent);
    let close = " ".repeat(indent - 4);
    let lines: String = items.iter().map(|item| format!("{pad}{item},\n")).collect();
    format!("(\n{lines}{close})")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::stubs::builtin;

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

    fn relations() -> Vec<Relation> {
        vec![Relation {
            name: "user".into(),
            column: "user_id".into(),
            model: "User".into(),
            module: "crate::models".into(),
            title: "name".into(),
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
            generate: true,
            table: None,
            relations: &relations,
            record_title_attribute: None,
            view: false,
            simple: false,
            managers: &["PostsRelationManager".to_owned()],
        };
        let expected = r#"use halogen::form::{DateTimePicker, Form, Operation, Select, TextInput, Toggle};
use halogen::relation_manager::RelationManagers;
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};

use crate::admin::relation_managers::PostsRelationManager;
use crate::models::{Tag, TagPolicy, User};

#[halogen::resource(model = Tag, policy = TagPolicy, record_title_attribute = Tag::name)]
impl halogen::ResourceHooks for TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            Select::relationship(Tag::user_id, User::name).label("User").required(),
            TextInput::new(Tag::name).required(),
            TextInput::new(Tag::description),
            Toggle::new(Tag::featured),
            DateTimePicker::new(Tag::published_at),
            TextInput::new(Tag::secret).password().revealable().required_on(Operation::Create),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table
            .columns((
                TextColumn::new(Tag::id).label("ID").sortable(),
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
        assert_eq!(resource.render(builtin("resource.rs.stub")), expected);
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
            generate: true,
            table: None,
            relations: &[],
            record_title_attribute: None,
            view: false,
            simple: false,
            managers: &[],
        };
        let code = resource.render(builtin("resource.rs.stub"));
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
            generate: true,
            table: None,
            relations: &[],
            record_title_attribute: None,
            view: false,
            simple: false,
            managers: &[],
        };
        let code = resource.render(builtin("resource.rs.stub"));
        assert!(code.contains("use halogen::HasOptions;\n"), "{code}");
        assert!(
            code.contains("use crate::models::{Kind, Priority, Status, Ticket, TicketPolicy};"),
            "{code}"
        );
        for line in [
            "Select::new(Ticket::status).enum_options().required(),",
            "Select::new(Ticket::priority).options([(Priority::Low, \"Low\"), (Priority::InReview, \"In review\")]),",
            "Select::new(Ticket::kind).enum_options(),",
            "TextColumn::new(Ticket::status).badge().labels(Status::options()).sortable(),",
            "TextColumn::new(Ticket::priority).badge().labels([(Priority::Low, \"Low\"), (Priority::InReview, \"In \
             review\")]).sortable(),",
            "SelectFilter::new(Ticket::kind).options(Kind::options()),",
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
            generate: true,
            table: None,
            relations: &[],
            record_title_attribute: None,
            view: false,
            simple: false,
            managers: &[],
        };
        let code = resource.render(builtin("resource.rs.stub"));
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
            "struct Tag { id: i64, name: String, email: String, code: Option<String>, rank: i32, notes: String }",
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
        };
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::models",
            generate: true,
            table: Some(&table),
            relations: &[],
            record_title_attribute: None,
            view: false,
            simple: false,
            managers: &[],
        };
        let code = resource.render(builtin("resource.rs.stub"));
        for line in [
            "TextInput::new(Tag::name).required().max_length(60),",
            "TextInput::new(Tag::email).email().required().max_length(255).unique(),",
            "TextInput::new(Tag::code),",
            "TextInput::new(Tag::rank).required().unique(),",
            "Textarea::new(Tag::notes).required(),",
            "TextColumn::new(Tag::id).label(\"ID\").sortable(),",
        ] {
            assert!(code.contains(line), "{line} in {code}");
        }
        assert!(!code.contains("TextColumn::new(Tag::notes)"), "{code}");
    }

    #[test]
    fn without_generate_the_form_and_table_are_empty() {
        let model = Model::parse("struct Tag { id: i64, code: i64 }", "Tag").unwrap();
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::policies",
            generate: false,
            table: None,
            relations: &[],
            record_title_attribute: None,
            view: false,
            simple: false,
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
        assert_eq!(resource.render(builtin("resource.rs.stub")), expected);
    }

    #[test]
    fn long_lists_are_split_into_tuples_the_builders_take() {
        let fields: String = (1..=20).map(|i| format!("pub flag_{i:02}: bool, ")).collect();
        let model = Model::parse(&format!("struct Tag {{ {fields} }}"), "Tag").unwrap();
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::models",
            generate: true,
            table: None,
            relations: &[],
            record_title_attribute: None,
            view: false,
            simple: false,
            managers: &[],
        };
        let code = resource.render(builtin("resource.rs.stub"));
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
        assert!(code.contains("Toggle::new(Tag::flag_16),\n            ))"));
    }

    #[test]
    fn an_export_adds_the_columns_the_table_doesnt_show() {
        assert_eq!(
            export_method("Post", &[], false),
            "    /// The list as a CSV file of the table's columns, streamed as it is written.
    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action
    }
"
        );
        assert_eq!(
            export_method("Post", &["slug", "views"], true),
            "    /// The list as an Excel workbook of the table's columns and the model's other columns, which the queue writes \
             and a notification links to.
    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action
            .columns((
                ExportColumn::new(Post::slug),
                ExportColumn::new(Post::views),
            ))
            .formats(Xlsx)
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
            import_method("Post", &columns),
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
            builtin("policy.rs.stub"),
            "User",
            "crate::models",
            "crate::models",
            false,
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
            generate: false,
            table: None,
            relations: &[],
            record_title_attribute: Some("code"),
            view: true,
            simple: false,
            managers: &[],
        };
        assert!(resource.render(builtin("resource.rs.stub")).contains(
            "#[halogen::resource(model = Tag, policy = TagPolicy, record_title_attribute = Tag::code, view = true)]"
        ));
        assert!(
            policy(builtin("policy.rs.stub"), "Tag", "crate::models", "crate::models", true)
                .ends_with("    }\n\n    pub fn view(_user: &User, _record: &Tag) -> bool {\n        true\n    }\n}\n")
        );
    }
}
