use std::path::Path;

use laravel::console::{Console, command};

use super::edit;
use super::make_exporter::{Target, named_at};
use super::model::Kind;
use super::project::{Flags, Note, report};
use super::stub::{self, ImportedColumn, MANAGED};

/// Let a model's resource import records from a CSV file, written through its form over a queue
/// batch.
#[command("make:halogen-importer")]
pub async fn make_importer(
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
    let form = edit::function_body(&target.source, "form").unwrap_or_default();
    let mut columns: Vec<(usize, ImportedColumn)> = target
        .model
        .fields
        .iter()
        .filter(|f| {
            f.relation.is_none() && !f.hidden && f.kind != Kind::PasswordHash && !MANAGED.contains(&f.name.as_str())
        })
        .filter_map(|f| {
            let (at, related) = written(form, name, &f.name)?;
            Some((
                at,
                ImportedColumn {
                    name: f.name.clone(),
                    related,
                    required: !f.nullable && !f.has_default,
                },
            ))
        })
        .collect();
    if columns.is_empty() {
        return Err(format!(
            "{}'s form writes none of {name}'s columns, which an import writes each row through: add its fields first.",
            target.resource
        ));
    }
    columns.sort_by_key(|(at, _)| *at);
    let columns: Vec<ImportedColumn> = columns.into_iter().map(|(_, column)| column).collect();
    let method = stub::import_method(name, &columns);
    target.add(base, &method, &[("halogen::import", &["ImportAction", "ImportColumn"])])
}

/// Where `form`, a form's code, writes `model`'s `column` with a field, as in
/// `TextInput::new(Post::title)`, and the related model's column that a relationship select labels
/// its records by, as `Category::name` in `Select::relationship(Post::category_id, Category::name)`.
/// None when only an entry shows it, a hidden field holds it, or nothing does.
fn written(form: &str, model: &str, column: &str) -> Option<(usize, Option<String>)> {
    let needle = format!("{model}::{column}");
    named_at(form, model, column).into_iter().find_map(|at| {
        let call = form[..at].trim_end().strip_suffix('(')?;
        let path_start = call
            .rfind(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
            .map_or(0, |i| i + 1);
        let (component, constructor) = call[path_start..].rsplit_once("::")?;
        if component.ends_with("Entry") || component == "Hidden" {
            return None;
        }
        let related = match constructor {
            "relationship" => {
                let rest = form[at + needle.len()..].trim_start().strip_prefix(',')?.trim_start();
                let end = rest
                    .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
                    .unwrap_or(rest.len());
                Some(rest[..end].to_owned())
            }
            _ => None,
        };
        Some((at, related))
    })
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
            "impl PostResource {\n    fn form(form: Form<Post>) -> Form<Post> {\n        form\n    }\n}\n",
        );
        assert_eq!(
            make(&project.0, "Post", &Flags::with(false, false)).unwrap_err(),
            "PostResource's form writes none of Post's columns, which an import writes each row through: add its \
             fields first."
        );
    }

    #[test]
    fn finds_the_field_that_writes_a_column() {
        let form = "form.components((TextInput::new(Post::title_case), Select::relationship(Post::user_id, \
                    User::name).required(), TextEntry::new(Post::views), Hidden::new(Post::slug), \
                    TextInput::new(Post::title)))";
        assert_eq!(
            written(form, "Post", "user_id"),
            Some((form.find("Post::user_id").unwrap(), Some("User::name".to_owned())))
        );
        assert!(written(form, "Post", "views").is_none());
        assert!(written(form, "Post", "slug").is_none());
        assert_eq!(written(form, "Post", "title").map(|(_, related)| related), Some(None));
    }
}
