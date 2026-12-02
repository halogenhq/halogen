//! The source of a generated resource and policy.

use std::collections::BTreeSet;

use laravel::str::Str;

use super::model::{Kind, Model};
use crate::model_column::label_for;

/// A `*_id` column whose prefix names a model, as `user_id` names `User`.
#[derive(Debug)]
pub struct Relation {
    pub column: String,
    pub model: String,
    /// The related model's text column that labels its records.
    pub title: String,
}

/// What the resource is generated from.
pub struct Resource<'a> {
    pub model: &'a Model,
    /// The module that exports the policy, such as `crate::models`.
    pub policy_module: &'a str,
    /// Whether to choose the fields and columns from the model's fields.
    pub generate: bool,
    pub relations: &'a [Relation],
}

/// The columns that the model fills in itself, which a form never writes.
pub const MANAGED: [&str; 4] = ["id", "created_at", "updated_at", "deleted_at"];

impl Resource<'_> {
    pub fn render(&self) -> String {
        let model = &self.model.name;
        let policy = format!("{model}Policy");
        let mut form_imports = BTreeSet::from(["Form"]);
        let mut table_imports = BTreeSet::from(["Table"]);
        let mut models = BTreeSet::from([model.clone()]);
        let (mut fields, mut columns, mut filters) = (Vec::new(), Vec::new(), Vec::new());

        if self.generate {
            for field in self
                .model
                .fields
                .iter()
                .filter(|f| (!f.hidden || f.kind == Kind::PasswordHash) && !f.is_relation && f.name != "deleted_at")
            {
                let name = &field.name;
                let column = format!("{model}::{name}");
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
                if let Some(relation) = self.relations.iter().find(|r| &r.column == name) {
                    let related = &relation.model;
                    let args = format!("({column}, {related}::{})", relation.title);
                    let label = label_for(&related_snake(name));
                    models.insert(related.clone());
                    form_imports.insert("Select");
                    table_imports.insert("SelectFilter");
                    fields.push(format!("Select::relationship{args}.label(\"{label}\"){required}"));
                    filters.push(format!("SelectFilter::relationship{args}.label(\"{label}\")"));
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
                    Kind::Integer => {
                        table_imports.insert("TextColumn");
                        columns.push(format!("TextColumn::new({column}).sortable()"));
                    }
                    _ => {}
                }
            }
        }

        let mut out = String::new();
        out += &format!("use halogen::form::{};\n", list(&form_imports));
        out += &format!("use halogen::table::{};\n\n", list(&table_imports));
        if self.policy_module == "crate::models" {
            models.insert(policy.clone());
            out += &format!("use crate::models::{};\n\n", list(&models));
        } else {
            let mut uses = [
                format!("use crate::models::{};\n", list(&models)),
                format!("use {}::{policy};\n", self.policy_module),
            ];
            uses.sort();
            out += &uses.concat();
            out += "\n";
        }

        let mut args = format!("model = {model}, policy = {policy}");
        if let Some(title) = self.model.title_column() {
            args += &format!(", record_title_attribute = \"{title}\"");
        }
        out += &format!("#[halogen::resource({args})]\n");
        out += &format!("impl {model}Resource {{\n");
        out += &format!("    fn form(form: Form<{model}>) -> Form<{model}> {{\n");
        out += &match fields.len() {
            0 => "        form\n".to_owned(),
            1..=MAX_TUPLE => format!("        form.components({})\n", tuple(&fields, 12)),
            _ => format!("        form{}\n", calls("components", &fields)),
        };
        out += "    }\n\n";
        out += &format!("    fn table(table: Table<{model}>) -> Table<{model}> {{\n");
        out += "        table";
        out += &calls("columns", &columns);
        out += &calls("filters", &filters);
        out += "\n    }\n}\n";
        out
    }
}

/// A policy that lets every panel user manage the model's records.
pub fn policy(model: &str) -> String {
    let models = list(&BTreeSet::from([model, "User"]));
    let plural = label_for(&model.plural().snake()).to_lowercase();
    format!(
        "use laravel::auth::policy;

use crate::models::{models};

pub struct {model}Policy;

/// Lets every user who may open the admin panel manage {plural}. Narrow it to your rules.
#[policy]
impl {model}Policy {{
    pub fn view_any(_user: &User) -> bool {{
        true
    }}

    pub fn create(_user: &User) -> bool {{
        true
    }}

    pub fn update(_user: &User, _record: &{model}) -> bool {{
        true
    }}

    pub fn delete(_user: &User, _record: &{model}) -> bool {{
        true
    }}
}}
"
    )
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
        }
    ";

    fn relations() -> Vec<Relation> {
        vec![Relation {
            column: "user_id".into(),
            model: "User".into(),
            title: "name".into(),
        }]
    }

    #[test]
    fn generates_fields_columns_and_filters_from_the_model() {
        let model = Model::parse(TAG, "Tag").unwrap();
        let relations = relations();
        let resource = Resource {
            model: &model,
            policy_module: "crate::models",
            generate: true,
            relations: &relations,
        };
        let expected = r#"use halogen::form::{DateTimePicker, Form, Operation, Select, TextInput, Toggle};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};

use crate::models::{Tag, TagPolicy, User};

#[halogen::resource(model = Tag, policy = TagPolicy, record_title_attribute = "name")]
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
                SelectFilter::relationship(Tag::user_id, User::name).label("User"),
                TernaryFilter::new(Tag::featured),
            ))
    }
}
"#;
        assert_eq!(resource.render(), expected);
    }

    #[test]
    fn without_generate_the_form_and_table_are_empty() {
        let model = Model::parse("struct Tag { id: i64, code: i64 }", "Tag").unwrap();
        let resource = Resource {
            model: &model,
            policy_module: "crate::policies",
            generate: false,
            relations: &[],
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
        assert_eq!(resource.render(), expected);
    }

    #[test]
    fn long_lists_are_split_into_tuples_the_builders_take() {
        let fields: String = (1..=20).map(|i| format!("pub flag_{i:02}: bool, ")).collect();
        let model = Model::parse(&format!("struct Tag {{ {fields} }}"), "Tag").unwrap();
        let resource = Resource {
            model: &model,
            policy_module: "crate::models",
            generate: true,
            relations: &[],
        };
        let code = resource.render();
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
    fn the_policy_of_the_user_model_names_it_once() {
        let policy = policy("User");
        assert!(policy.contains("use crate::models::User;\n"));
        assert!(policy.contains("manage users."));
        assert!(policy.contains("pub fn delete(_user: &User, _record: &User) -> bool"));
    }
}
