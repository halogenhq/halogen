use std::any::TypeId;
use std::path::PathBuf;

use serde::Serialize;
use serde_json::Value;

use crate::redaction::{redact, redact_user_defaults};
use crate::resource::pages::visible_schema;
use crate::{ModelResource, PanelUser, Resource};

/// Asserts that the schema of the resource `R`, as `user`, whose role is `role`, may see it, is the
/// one in `tests/snapshots/<slug>.<role>.json` under the host crate, such as `posts.admin.json`, a
/// nested resource's under its own slug, such as `agenda-items.admin.json`. A
/// stale snapshot is rewritten and the assertion fails, so that a change to what a role may see shows in
/// the diff of its own file, to review and commit. A missing one is written, and fails where `CI` is set.
///
/// The snapshot is the schema that every page of the resource sends, its form and its list's table,
/// with no relationship filter's options, which are records rather than what the role may see.
/// Before it is compared, it is redacted so that it holds the same on every run and machine:
///
/// - the application's URL, `APP_URL`, which begins the host URLs, reads `{APP_URL}`;
/// - a date and time, such as a field's default of now, reads `[timestamp]`;
/// - the default that a field's `default_with` gives the user, such as their own key as a post's
///   author, reads `[default_with]`;
/// - the value of a CSRF token, a password, a secret or an API key, by its key, such as `_token`,
///   `csrfToken`, `password`, `client_secret` or `api_key`, reads `[redacted]`, and so does a URL's
///   `signature`.
///
/// ```ignore
/// #[laravel::test]
/// async fn each_role_sees_its_own_post_form(_app: Application) -> laravel::Result<()> {
///     let admin = User::factory().admin().create().await?;
///     assert_schema_snapshot::<PostResource>(&admin, Role::Admin).await
/// }
/// ```
///
/// # Panics
///
/// Panics when the snapshot is stale, after rewriting it, when it is missing where `CI` is set, and when
/// `role` isn't serialized as a string.
pub async fn assert_schema_snapshot<R>(user: &R::User, role: impl Serialize) -> laravel::Result<()>
where
    R: ModelResource + Resource<R::User> + Default,
    R::User: PanelUser,
{
    let slug = R::default().identity().slug().to_owned();
    let panel = crate::panel::current::<R::User>().await?;
    // A nested resource isn't at its slug alone, so it is found by its model under its parent's.
    let resource = match panel.find(&slug) {
        Ok(resource) => resource,
        Err(_) => panel
            .resources
            .iter()
            .find(|resource| {
                resource.identity().slug() == slug && resource.identity().model() == TypeId::of::<R::Model>()
            })
            .ok_or_else(|| laravel::abort(404))?,
    };
    let (schema, access) = visible_schema(&**resource, user).await?;
    let mut snapshot = serde_json::to_value(schema)?;
    redact_user_defaults(&mut snapshot["form"], &access.defaults());
    redact(&mut snapshot, laravel::config().app.url.trim_end_matches('/'));
    let role = match serde_json::to_value(role)? {
        Value::String(role) => role,
        role => panic!("a role names its snapshot's file, which {role} can't"),
    };
    let directory = std::env::var_os("CARGO_MANIFEST_DIR").map_or_else(PathBuf::new, PathBuf::from);
    let path = directory.join("tests/snapshots").join(format!("{slug}.{role}.json"));
    let expected = serde_json::to_string_pretty(&snapshot)? + "\n";
    let actual = std::fs::read_to_string(&path).ok();
    if actual.as_deref() != Some(expected.as_str()) {
        std::fs::create_dir_all(path.parent().unwrap_or(&directory))?;
        std::fs::write(&path, &expected)?;
        assert!(
            actual.is_none(),
            "{} was stale and has been rewritten; review and commit it",
            path.display()
        );
        assert!(
            !is_ci(std::env::var("CI").ok().as_deref()),
            "{} doesn't exist: run the test on your machine, which writes it, and commit it",
            path.display()
        );
    }
    Ok(())
}

fn is_ci(ci: Option<&str>) -> bool {
    ci.is_some_and(|ci| !matches!(ci, "" | "false"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_snapshot_fails_where_ci_is_set() {
        assert!(is_ci(Some("true")));
        assert!(is_ci(Some("1")));
        for local in [None, Some(""), Some("false")] {
            assert!(!is_ci(local), "{local:?}");
        }
    }
}
