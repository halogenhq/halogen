//! The application's own `make:halogen-user` command, written from its `User`.

use laravel::str::Str;

use super::USER_MODEL;
use crate::console::model::{Crate, Enum, Field, Kind, Model};
use crate::console::project::Project;
use crate::console::stub::Uses;
use crate::console::stub::resource::MANAGED;

/// The columns of `User` that `make:halogen-user` always knows how to fill in.
const USER_COLUMNS: [&str; 4] = ["name", "email", "password", "email_verified_at"];

/// A column that a panel's access rule may read, such as `role` or `is_admin`, which the command
/// takes as an option too.
enum Granting<'a> {
    Enum(&'a Enum),
    Flag,
}

fn granting<'a>(field: &Field, krate: &'a Crate) -> Option<Granting<'a>> {
    if field.nullable || field.relation.is_some() {
        return None;
    }
    match field.kind {
        Kind::Other => krate
            .find_enum(&field.type_name)
            .filter(|enumeration| enumeration.has_options)
            .map(Granting::Enum),
        Kind::Boolean => field.name.starts_with("is_").then_some(Granting::Flag),
        _ => None,
    }
}

/// The source of `make:halogen-user` for `user`, or why there's none.
pub(super) fn user_command(project: &Project, user: &Model, krate: &Crate) -> Result<String, String> {
    let has = |name: &str, kind: Kind| user.fields.iter().any(|f| f.name == name && f.kind == kind);
    if !has("email", Kind::Text) || !has("password", Kind::PasswordHash) {
        return Err(format!(
            "`User` in {USER_MODEL} has no `email: String` or no `password: PasswordHash` to log in with."
        ));
    }
    let (mut name_argument, mut name_prompt, mut name_value) = (String::new(), String::new(), "");
    if has("name", Kind::Text) {
        name_argument = project.render("user-command.name.argument.rs.stub", &[]);
        name_prompt = project.render("user-command.name.prompt.rs.stub", &[]);
        name_value = "            name: &name,\n";
    }
    let (mut verified_argument, mut verified_value) = (String::new(), "");
    if has("email_verified_at", Kind::Timestamp) {
        verified_argument = project.render("user-command.verified.argument.rs.stub", &[]);
        verified_value = "            email_verified_at: verified.then(laravel::now),\n";
    }

    let (mut arguments, mut prompts, mut values) = (String::new(), String::new(), String::new());
    let mut uses = Uses::default();
    for (module, item) in [
        ("crate::models", "User"),
        ("halogen::json", "Map"),
        ("halogen::json", "Value"),
        ("laravel", "db"),
        ("laravel::console", "Console"),
        ("laravel::console", "command"),
        ("laravel::model", "create"),
        ("laravel::validation", "DatabaseRules"),
        ("laravel::validation", "Rule"),
        ("laravel::validation", "Rules"),
        ("laravel::validation", "ValidationError"),
    ] {
        uses.add(module, item);
    }
    for field in &user.fields {
        let Some(granting) = granting(field, krate) else {
            continue;
        };
        let column = field.name.as_str();
        values.push_str(&format!("            {column},\n"));
        match granting {
            Granting::Flag => {
                arguments.push_str(&project.render("user-command.flag.argument.rs.stub", &[("column", column)]));
            }
            Granting::Enum(enumeration) => {
                uses.add(&enumeration.module, &enumeration.name);
                uses.add("halogen", "HasOptions");
                uses.add("halogen::json", "from_value");
                uses.add("laravel::console", "Choice");
                let words = column.replace('_', " ");
                arguments.push_str(&project.render(
                    "user-command.enum.argument.rs.stub",
                    &[("column", column), ("words", &words)],
                ));
                prompts.push_str(&project.render(
                    "user-command.enum.value.rs.stub",
                    &[
                        ("column", column),
                        ("words", &words),
                        ("label", &words.upper_first()),
                        ("enum", &enumeration.name),
                    ],
                ));
            }
        }
    }
    let connection = match &user.connection {
        Some(name) => format!("db::connection(\"{name}\")?"),
        None => "db::default_connection()?".to_owned(),
    };
    Ok(project.render(
        "user-command.rs.stub",
        &[
            ("connection", &connection),
            ("table", &user.table),
            ("uses", &uses.lines()),
            ("name_argument", &name_argument),
            ("verified_argument", &verified_argument),
            ("column_arguments", &arguments),
            ("name_prompt", &name_prompt),
            ("column_prompts", &prompts),
            ("name_value", name_value),
            ("verified_value", verified_value),
            ("column_values", &values),
        ],
    ))
}

/// The required columns of `user` that `make:halogen-user` leaves unset, which a `create!` can't
/// leave out.
pub(super) fn unset_columns<'a>(user: &'a Model, krate: &Crate) -> Vec<&'a str> {
    user.fields
        .iter()
        .filter(|f| !f.nullable && !f.has_default && f.relation.is_none() && granting(f, krate).is_none())
        .map(|f| f.name.as_str())
        .filter(|name| !MANAGED.contains(name) && !USER_COLUMNS.contains(name))
        .collect()
}
