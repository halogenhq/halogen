//! The source of a generated resource, policy, export and import.

use std::collections::{BTreeMap, BTreeSet};

use laravel::str::Str;

use super::model::{Kind, Model};
use super::stubs::render;
use crate::model_column::label_for;

/// A `*_id` column whose prefix names a model, as `user_id` names `User`.
#[derive(Debug)]
pub struct Relation {
    pub column: String,
    pub model: String,
    /// The module that imports the model, such as `crate::models`.
    pub module: String,
    /// The related model's text column that labels its records.
    pub title: String,
}

/// What the resource is generated from.
pub struct Resource<'a> {
    pub model: &'a Model,
    /// The module that imports the model, such as `crate::models`.
    pub module: &'a str,
    /// The module that exports the policy, such as `crate::policies`.
    pub policy_module: &'a str,
    /// Whether to choose the fields and columns from the model's fields.
    pub generate: bool,
    pub relations: &'a [Relation],
    /// The column that labels the records, or else the model's [`title_column`](Model::title_column).
    pub record_title_attribute: Option<&'a str>,
    /// Whether the policy's `view` authorizes the View page, rather than `update`.
    pub view: bool,
}

/// The columns that the model fills in itself, which a form never writes.
pub const MANAGED: [&str; 4] = ["id", "created_at", "updated_at", "deleted_at"];

impl Resource<'_> {
    /// The resource, from `stub`, the template `resource.rs.stub`.
    pub fn render(&self, stub: &str) -> String {
        let model = &self.model.name;
        let policy = format!("{model}Policy");
        let mut body = Body::new(self.model, self.module, self.relations, self.generate, &[]);
        body.uses(self.policy_module, &policy);

        let mut args = format!("model = {model}, policy = {policy}");
        if let Some(title) = self.record_title_attribute.or_else(|| self.model.title_column()) {
            args += &format!(", record_title_attribute = {model}::{title}");
        }
        if self.view {
            args += ", view = true";
        }
        render(
            stub,
            &[
                ("uses", &body.uses_lines()),
                ("arguments", &args),
                ("resource", &format!("{model}Resource")),
                ("model", model),
                ("form", &body.form()),
                ("table", &body.table()),
            ],
        )
    }
}

/// What a relation manager is generated from: the owner model's relation, such as `User::posts`, and
/// its related model.
pub struct RelationManager<'a> {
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
}

impl RelationManager<'_> {
    /// The manager's type: `PostsRelationManager` for `posts`.
    pub fn name(relation: &str) -> String {
        format!("{}RelationManager", relation.studly())
    }

    /// The relation manager, from `stub`, the template `relation-manager.rs.stub`.
    pub fn render(&self, stub: &str) -> String {
        let related = &self.related.name;
        let skip: Vec<&str> = self.foreign_key.into_iter().collect();
        let mut body = Body::new(self.related, self.related_module, self.relations, self.generate, &skip);
        body.uses(self.owner_module, self.owner);
        let title = self.related.title_column();
        // Attaching searches the records by their title, so a model without one can't attach.
        let links = self.many && title.is_some();

        let (actions_uses, actions) = match links {
            true => (
                "use halogen::action::{AttachAction, CreateAction, DetachAction, EditAction};\n",
                "\n    fn header_actions(actions: HeaderActions) -> HeaderActions {
        actions.add::<CreateAction>().add::<AttachAction>()
    }

    fn record_actions(actions: RecordActions) -> RecordActions {
        actions.add::<EditAction>().add::<DetachAction>()
    }
",
            ),
            false => ("", ""),
        };
        let mut uses = format!("{actions_uses}{}", body.uses_lines());
        if links {
            uses = uses.replacen(
                "use halogen::table::",
                "use halogen::relation_manager::{HeaderActions, RecordActions};\nuse halogen::table::",
                1,
            );
        }

        let mut args = format!("relationship = {}::{}", self.owner, self.relation);
        if let Some(title) = title {
            args += &format!(", record_title_attribute = {related}::{title}");
        }
        render(
            stub,
            &[
                ("uses", &uses),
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
    /// names; without it, none.
    fn new(model: &Model, module: &str, relations: &[Relation], generate: bool, skip: &[&str]) -> Self {
        let mut body = Self {
            form_imports: BTreeSet::from(["Form"]),
            table_imports: BTreeSet::from(["Table"]),
            crate_uses: BTreeMap::from([(module.to_owned(), BTreeSet::from([model.name.clone()]))]),
            fields: Vec::new(),
            columns: Vec::new(),
            filters: Vec::new(),
        };
        if generate {
            body.generate(model, relations, skip);
        }
        body
    }

    fn generate(&mut self, model: &Model, relations: &[Relation], skip: &[&str]) {
        let Self {
            form_imports,
            table_imports,
            crate_uses,
            fields,
            columns,
            filters,
        } = self;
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
            // A create can't leave a required password out, so the form asks for one there.
            if field.kind == Kind::PasswordHash {
                if !required.is_empty() {
                    form_imports.extend(["Operation", "TextInput"]);
                    fields.push(format!(
                        "TextInput::new({column}).password().required_on(Operation::Create)"
                    ));
                }
                continue;
            }
            let writable = !MANAGED.contains(&name.as_str());
            if let Some(relation) = relations.iter().find(|r| &r.column == name) {
                let related = &relation.model;
                let title = &relation.title;
                let label = label_for(&related_snake(name));
                crate_uses
                    .entry(relation.module.clone())
                    .or_default()
                    .insert(related.clone());
                form_imports.insert("Select");
                fields.push(format!(
                    "Select::relationship({column}, {related}::{title}).label(\"{label}\"){required}"
                ));
                // A filter constrains through the model's `#[belongs_to]` relation on the key.
                if let Some(belongs_to) = model.fields.iter().find(|candidate| {
                    candidate.relation.as_ref().is_some_and(|candidate_relation| {
                        candidate_relation.kind == "belongs_to"
                            && candidate_relation.related.as_deref() == Some(related.as_str())
                            && candidate_relation
                                .foreign_key
                                .as_deref()
                                .unwrap_or(&format!("{}_id", candidate.name))
                                == name.as_str()
                    })
                }) {
                    table_imports.insert("SelectFilter");
                    filters.push(format!(
                        "SelectFilter::relationship({model_name}::{}, {related}::{title}).label(\"{label}\")",
                        belongs_to.name
                    ));
                }
                continue;
            }
            match field.kind {
                Kind::Text => {
                    let email = if name == "email" { ".email()" } else { "" };
                    table_imports.insert("TextColumn");
                    if writable {
                        form_imports.insert("TextInput");
                        fields.push(format!("TextInput::new({column}){email}{required}"));
                    }
                    columns.push(format!("TextColumn::new({column}).sortable().searchable()"));
                }
                Kind::Boolean if !field.nullable => {
                    table_imports.extend(["IconColumn", "TernaryFilter"]);
                    if writable {
                        form_imports.insert("Toggle");
                        fields.push(format!("Toggle::new({column})"));
                    }
                    columns.push(format!("IconColumn::new({column}).boolean()"));
                    filters.push(format!("TernaryFilter::new({column})"));
                }
                Kind::Timestamp | Kind::Date => {
                    let date_format = if field.kind == Kind::Date { "date" } else { "date_time" };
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
                    let decimal_places = if field.kind == Kind::Integer { 0 } else { 2 };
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
                _ => {}
            }
        }
    }

    /// Imports `item` from `module`.
    fn uses(&mut self, module: &str, item: &str) {
        self.crate_uses
            .entry(module.to_owned())
            .or_default()
            .insert(item.to_owned());
    }

    /// The `use` lines of the form's and the table's builders, then those of the application's
    /// items.
    fn uses_lines(&self) -> String {
        let builders = format!(
            "use halogen::form::{};\nuse halogen::table::{};\n",
            list(&self.form_imports),
            list(&self.table_imports),
        );
        let crate_uses: String = self
            .crate_uses
            .iter()
            .map(|(module, items)| format!("use {module}::{};\n", list(items)))
            .collect();
        format!("{builders}\n{}", crate_uses.trim_end())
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
pub fn export_method(model: &str, columns: &[&str], xlsx: bool) -> String {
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
        out += "\n            .columns([\n";
        for column in columns {
            out += &format!("                ExportColumn::new({model}::{column}),\n");
        }
        out += "            ])";
    }
    if xlsx {
        out += "\n            .format(ExportFormat::Xlsx)";
    }
    out += "\n    }\n";
    out
}

/// A column that an import writes through the form: its name, the related model's column that
/// looks a relationship's record up, as `Category::name`, and whether a file must map it.
#[derive(Debug, PartialEq, Eq)]
pub struct ImportedColumn {
    pub name: String,
    pub related: Option<String>,
    pub required: bool,
}

/// A resource's `fn import` over `model`, of `columns`.
pub fn import_method(model: &str, columns: &[ImportedColumn]) -> String {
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
pub fn policy(stub: &str, model: &str, model_module: &str, user_module: &str, view: bool) -> String {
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
pub fn view_method(model: &str) -> String {
    format!("    pub fn view(_user: &User, _record: &{model}) -> bool {{\n        true\n    }}\n")
}

/// `user` for `user_id`, and `blog_post` for `BlogPost`.
fn related_snake(name: &str) -> String {
    name.strip_suffix("_id").unwrap_or(name).snake()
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
            relations: &relations,
            record_title_attribute: None,
            view: false,
        };
        let expected = r#"use halogen::form::{DateTimePicker, Form, Operation, Select, TextInput, Toggle};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};

use crate::models::{Tag, TagPolicy, User};

#[halogen::resource(model = Tag, policy = TagPolicy, record_title_attribute = Tag::name)]
impl TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            Select::relationship(Tag::user_id, User::name).label("User").required(),
            TextInput::new(Tag::name).required(),
            TextInput::new(Tag::description),
            Toggle::new(Tag::featured),
            DateTimePicker::new(Tag::published_at),
            TextInput::new(Tag::secret).password().required_on(Operation::Create),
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
            relations: &[],
            record_title_attribute: None,
            view: false,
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
    fn a_key_without_a_belongs_to_relation_gets_no_filter() {
        let model = Model::parse("struct Tag { id: i64, user_id: i64 }", "Tag").unwrap();
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::models",
            generate: true,
            relations: &relations(),
            record_title_attribute: None,
            view: false,
        };
        let code = resource.render(builtin("resource.rs.stub"));
        assert!(code.contains("Select::relationship(Tag::user_id, User::name)"));
        assert!(!code.contains("SelectFilter"));
    }

    #[test]
    fn without_generate_the_form_and_table_are_empty() {
        let model = Model::parse("struct Tag { id: i64, code: i64 }", "Tag").unwrap();
        let resource = Resource {
            model: &model,
            module: "crate::models",
            policy_module: "crate::policies",
            generate: false,
            relations: &[],
            record_title_attribute: None,
            view: false,
        };
        let expected = "use halogen::form::Form;
use halogen::table::Table;

use crate::models::Tag;
use crate::policies::TagPolicy;

#[halogen::resource(model = Tag, policy = TagPolicy)]
impl TagResource {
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
            relations: &[],
            record_title_attribute: None,
            view: false,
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
            .columns([
                ExportColumn::new(Post::slug),
                ExportColumn::new(Post::views),
            ])
            .format(ExportFormat::Xlsx)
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
            relations: &[],
            record_title_attribute: Some("code"),
            view: true,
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
