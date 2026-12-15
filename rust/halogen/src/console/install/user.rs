//! The application's own `make:halogen-user` command, written from its `User`.

use super::USER_MODEL;
use crate::console::model::{Kind, Model};
use crate::console::project::Project;
use crate::console::stub::resource::MANAGED;

/// The columns of `User` that `make:halogen-user` fills in.
const USER_COLUMNS: [&str; 4] = ["name", "email", "password", "email_verified_at"];

/// The source of `make:halogen-user` for `user`, or why there's none.
pub(super) fn user_command(project: &Project, user: &Model) -> Result<String, String> {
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
        name_value = "        name: &name,\n";
    }
    let (mut verified_argument, mut verified_value) = (String::new(), "");
    if has("email_verified_at", Kind::Timestamp) {
        verified_argument = project.render("user-command.verified.argument.rs.stub", &[]);
        verified_value = "        email_verified_at: verified.then(laravel::now),\n";
    }
    Ok(project.render(
        "user-command.rs.stub",
        &[
            ("name_argument", &name_argument),
            ("verified_argument", &verified_argument),
            ("name_prompt", &name_prompt),
            ("name_value", name_value),
            ("verified_value", verified_value),
        ],
    ))
}

/// The required columns of `user` that `make:halogen-user` leaves unset, which a `create!` can't
/// leave out.
pub(super) fn unset_columns(user: &Model) -> Vec<&str> {
    user.fields
        .iter()
        .filter(|f| !f.nullable && !f.has_default && f.relation.is_none())
        .map(|f| f.name.as_str())
        .filter(|name| !MANAGED.contains(name) && !USER_COLUMNS.contains(name))
        .collect()
}
