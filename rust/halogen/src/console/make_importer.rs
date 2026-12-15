use std::collections::{HashMap, HashSet};
use std::path::Path;

use laravel::console::{Console, command};
use syn::visit::{self, Visit};
use syn::{Block, Expr, ExprCall, ImplItem, Item};

use super::make_exporter::Target;
use super::model::Kind;
use super::project::{Flags, Note, report};
use super::stub::{self, ImportedColumn, MANAGED};

/// Let a model's resource import records from a CSV file, written through its form over a queue
/// batch.
#[command("make:halogen-importer")]
pub(super) async fn make_importer(
    /// The model whose resource imports, such as `Post`.
    #[arg(value_name = "MODEL")]
    name: Option<String>,
    #[command(flatten)] flags: Flags,
    console: &mut Console,
) -> u8 {
    let base = laravel::config().app.base_path.clone();
    let made = match flags.generate {
        true => Err(
            "An import writes each row through the resource's form, so its columns are the form's: \
                     `make:halogen-importer` takes no --generate."
                .to_owned(),
        ),
        false => flags
            .model_required(name.as_deref())
            .and_then(|model| make(&base, &model, &flags)),
    };
    report(console, made)
}

/// Adds `fn import` to `model`'s resource under the project at `base`, with a column for each of
/// the model's columns that a field of the form writes: an import writes each row through the form.
pub(crate) fn make(base: &Path, model: &str, flags: &Flags) -> Result<Vec<Note>, String> {
    let target = Target::read(base, model, flags, "import")?;
    let name = &target.model.name;
    let columns: Vec<ImportedColumn> = written(&target.source, name)
        .into_iter()
        .filter_map(|(column, related)| {
            let field = target.model.fields.iter().find(|f| {
                f.name == column
                    && f.relation.is_none()
                    && !f.hidden
                    && f.kind != Kind::PasswordHash
                    && !MANAGED.contains(&f.name.as_str())
            })?;
            Some(ImportedColumn {
                name: column,
                related,
                required: !field.nullable && !field.has_default,
            })
        })
        .collect();
    if columns.is_empty() {
        return Err(format!(
            "{}'s form writes none of {name}'s columns, which an import writes each row through: add its fields first.",
            target.resource
        ));
    }
    let method = stub::import_method(name, &columns);
    target.add(base, &method, &[("halogen::import", &["ImportAction", "ImportColumn"])])
}

/// The columns of `model` that the form of the resource in `source`, a file of Rust, writes, in the
/// order of their fields, each with the related model's column that a relationship select labels its
/// records by, as `Category::name` in `Select::relationship(Post::category_id, Category::name)`.
///
/// Nothing lists a resource's form fields without compiling the application, so they are read from
/// `fn form`'s code: each `Component::new(Model::column)` and `Select::relationship(Model::column,
/// Related::title)`, and those of the functions of the file that it calls, such as a `fn
/// publishing()` that returns a section of fields. An entry shows a value and a hidden field keeps
/// one, so neither writes a column for an import.
fn written(source: &str, model: &str) -> Vec<(String, Option<String>)> {
    let Ok(file) = syn::parse_file(source) else {
        return Vec::new();
    };
    let mut functions = HashMap::new();
    for item in &file.items {
        match item {
            Item::Fn(function) => {
                functions
                    .entry(function.sig.ident.to_string())
                    .or_insert(&*function.block);
            }
            Item::Impl(implementation) => {
                for item in &implementation.items {
                    if let ImplItem::Fn(function) = item {
                        functions
                            .entry(function.sig.ident.to_string())
                            .or_insert(&function.block);
                    }
                }
            }
            _ => {}
        }
    }
    let Some(form) = functions.get("form").copied() else {
        return Vec::new();
    };
    let mut fields = FormFields {
        model,
        functions: &functions,
        followed: HashSet::from(["form".to_owned()]),
        columns: Vec::new(),
    };
    fields.visit_block(form);
    fields.columns
}

/// Collects the columns that a form's fields write, following the functions of the file it calls.
struct FormFields<'a> {
    model: &'a str,
    functions: &'a HashMap<String, &'a Block>,
    followed: HashSet<String>,
    columns: Vec<(String, Option<String>)>,
}

impl<'ast> Visit<'ast> for FormFields<'_> {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Expr::Path(function) = &*call.func {
            let segments: Vec<String> = function.path.segments.iter().map(|s| s.ident.to_string()).collect();
            match segments.as_slice() {
                [.., component, constructor] if component != "Self" => {
                    let mut arguments = call.args.iter().map(path_of);
                    if let Some(Some(path)) = arguments.next()
                        && let [owner, column] = path.as_slice()
                        && owner == self.model
                        && !component.ends_with("Entry")
                        && component != "Hidden"
                        && !self.columns.iter().any(|(written, _)| written == column)
                    {
                        let related = match constructor.as_str() {
                            "relationship" => arguments.next().flatten().map(|path| path.join("::")),
                            _ => None,
                        };
                        self.columns.push((column.clone(), related));
                    }
                }
                [helper] | [_, helper] => {
                    if let Some(block) = self.functions.get(helper)
                        && self.followed.insert(helper.clone())
                    {
                        self.visit_block(block);
                    }
                }
                _ => {}
            }
        }
        visit::visit_expr_call(self, call);
    }
}

/// The segments of `expr` when it is a path, as `["Post", "title"]` for `Post::title`.
fn path_of(expr: &Expr) -> Option<Vec<String>> {
    match expr {
        Expr::Path(path) => Some(path.path.segments.iter().map(|s| s.ident.to_string()).collect()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::make_exporter::tests::Scratch;

    #[test]
    fn imports_the_columns_that_the_form_writes() {
        let project = Scratch::new("make-importer");

        let notes = make(&project.0, "Post", &Flags::with(false, false)).unwrap();
        assert_eq!(
            notes,
            [Note::Done(
                "Added `fn import` to PostResource in src/admin/resources/posts.rs.".to_owned()
            )]
        );
        let resource = project.read("src/admin/resources/posts.rs");
        assert!(
            resource.contains("use halogen::import::{ImportAction, ImportColumn};\n"),
            "{resource}"
        );
        let columns = [
            "ImportColumn::new(Post::title).required_mapping(),",
            "ImportColumn::relationship(Post::category_id, Category::name),",
            "ImportColumn::new(Post::published),",
        ];
        let at: Vec<usize> = columns
            .iter()
            .map(|column| {
                resource
                    .find(column)
                    .unwrap_or_else(|| panic!("{column} in {resource}"))
            })
            .collect();
        assert!(at.is_sorted(), "the form's order: {resource}");
        assert!(
            !resource.contains("Post::created_at)."),
            "an entry writes nothing: {resource}"
        );

        assert!(
            make(&project.0, "Post", &Flags::with(false, false))
                .unwrap_err()
                .contains("Pass --force to replace it.")
        );
        make(&project.0, "Post", &Flags::with(false, true)).unwrap();
        assert_eq!(
            project
                .read("src/admin/resources/posts.rs")
                .matches("fn import(")
                .count(),
            1
        );
    }

    #[test]
    fn a_form_that_writes_no_column_is_an_error() {
        let project = Scratch::new("make-importer-empty");
        project.write(
            "src/admin/resources/posts.rs",
            "impl halogen::ResourceHooks for PostResource {\n    fn form(form: Form<Post>) -> Form<Post> {\n        form\n    }\n}\n",
        );
        assert_eq!(
            make(&project.0, "Post", &Flags::with(false, false)).unwrap_err(),
            "PostResource's form writes none of Post's columns, which an import writes each row through: add its \
             fields first."
        );
    }

    #[test]
    fn finds_the_fields_that_write_a_column_through_the_forms_helpers() {
        let source = r#"
            #[halogen::resource(model = Post, policy = PostPolicy)]
            impl halogen::ResourceHooks for PostResource {
                fn form(form: Form<Post>) -> Form<Post> {
                    form.components((
                        TextInput::new(Post::title_case),
                        Section::new("Publishing").schema(Self::publishing()),
                        TextEntry::new(Post::views),
                        Hidden::new(Post::slug),
                        details(),
                        TextInput::new(Post::title),
                    ))
                }

                fn publishing() -> impl IntoComponents<dyn FormComponent<Post>> {
                    (
                        Select::relationship(Post::user_id, User::name).required(),
                        Toggle::new(Post::published),
                    )
                }
            }

            fn details() -> Grid<Post> {
                Grid::new(2).schema((TextInput::new(Comment::body), Textarea::new(Post::excerpt), details()))
            }
        "#;
        assert_eq!(
            written(source, "Post"),
            [
                ("title_case".to_owned(), None),
                ("user_id".to_owned(), Some("User::name".to_owned())),
                ("published".to_owned(), None),
                ("excerpt".to_owned(), None),
                ("title".to_owned(), None),
            ]
        );
        assert!(written("fn table() {}", "Post").is_empty());
        assert!(written("fn broken( {", "Post").is_empty());
    }
}
