use laravel::auth::Authenticatable;
use laravel::context::Context;
use serde::Serialize;
use serde_json::Value;

use crate::{Panel, PanelId};

/// Asserts that the props that `panel` gives each of its asset modules' components named
/// `component`, as its custom fields, columns and entries and its render hooks whose props are set
/// once serialize them, are what `schema` describes: the component's `<name>.schema.json`, which its
/// renderer's types are generated from. A prop renamed in Rust while its schema stays fails, and so
/// does a component that the panel doesn't render. Plugins register as
/// [`assert_panel_boots`](super::assert_panel_boots) registers them. It needs the `contract-checks`
/// feature.
///
/// ```ignore
/// #[laravel::test]
/// async fn the_map_pickers_props_are_what_its_schema_describes(_app: Application) {
///     halogen::testing::assert_custom_props(
///         &app::admin::panel(),
///         "MapPicker",
///         include_str!("../resources/js/halogen/map-picker.schema.json"),
///     );
/// }
/// ```
///
/// # Panics
///
/// When `schema` isn't a JSON Schema, when the panel renders no `component` whose props are set once,
/// and with every owner whose props `schema` doesn't describe, by each error's JSON pointer and rule.
#[track_caller]
pub fn assert_custom_props<U: Authenticatable + Serialize, P: PanelId>(
    panel: &Panel<U, P>,
    component: &str,
    schema: &str,
) {
    let validator = validator(component, schema);
    let panel = match Context::current() {
        Some(_) => panel.with_plugins(Some(&laravel::config())),
        None => panel.with_plugins(None),
    };
    let mut owners = 0;
    let mut problems = Vec::new();
    for (owner, props) in panel.checks.props_of(component) {
        owners += 1;
        problems.extend(violations(&validator, owner, props));
    }
    assert!(
        owners > 0,
        "the panel renders no component `{component}` whose props are set once: no custom field, column or entry, \
         and no render hook's `props(..)`"
    );
    assert!(
        problems.is_empty(),
        "the props of `{component}` aren't what its schema describes:\n{}",
        problems.join("\n")
    );
}

/// The validator of `schema`, the JSON Schema of `component`'s props.
#[track_caller]
pub(super) fn validator(component: &str, schema: &str) -> jsonschema::Validator {
    let schema: Value = serde_json::from_str(schema)
        .unwrap_or_else(|error| panic!("the schema of `{component}`'s props isn't JSON: {error}"));
    jsonschema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .offline()
        .should_validate_formats(true)
        .build(&schema)
        .unwrap_or_else(|error| panic!("the schema of `{component}`'s props isn't a JSON Schema: {error}"))
}

/// What `validator` refuses of the `props` that `owner` gives, each as a line with its JSON pointer
/// and the schema's rule.
pub(super) fn violations<'a>(
    validator: &'a jsonschema::Validator,
    owner: &'a str,
    props: &'a Value,
) -> impl Iterator<Item = String> + 'a {
    validator.iter_errors(props).map(move |error| {
        let at = match error.instance_path().to_string() {
            pointer if pointer.is_empty() => String::new(),
            pointer => format!(", at `{pointer}`"),
        };
        format!("- {owner}{at}: {error} ({})", error.schema_path())
    })
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use laravel::auth::Authenticatable;
    use laravel::hash::PasswordHash;
    use serde::Serialize;

    use super::assert_custom_props;
    use crate::render_hook::{HookComponent, RenderHook};
    use crate::{Panel, any_user};

    #[derive(Clone, Serialize)]
    struct User;

    impl Authenticatable for User {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            1
        }

        fn auth_password(&self) -> Option<&PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    /// A banner's props, whose Rust field `status_code` [`SCHEMA`] calls `status`.
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct BannerProps {
        status_code: u16,
    }

    struct Banner;

    impl HookComponent for Banner {
        const COMPONENT: &'static str = "Banner";
        type Props = BannerProps;
    }

    const SCHEMA: &str = r#"{
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "type": "object",
        "properties": { "status": { "type": "integer" } },
        "required": ["status"],
        "additionalProperties": false
    }"#;

    fn panel() -> Panel<User> {
        Panel::new(any_user::<User>).render_hook::<Banner>(RenderHook::SidebarNavEnd, BannerProps { status_code: 301 })
    }

    fn failure(run: impl FnOnce()) -> String {
        let panic = catch_unwind(AssertUnwindSafe(run)).expect_err("the assertion fails");
        panic.downcast_ref::<String>().cloned().unwrap_or_default()
    }

    #[test]
    fn props_that_their_schema_describes_conform() {
        assert_custom_props(&panel(), "Banner", &SCHEMA.replace("\"status\"", "\"statusCode\""));
    }

    #[test]
    fn a_prop_that_its_schema_names_otherwise_fails() {
        let report = failure(|| assert_custom_props(&panel(), "Banner", SCHEMA));
        assert!(
            report.contains("the props of `Banner` aren't what its schema describes"),
            "{report}"
        );
        assert!(
            report.contains("- render hook `sidebarNavEnd`: \"status\" is a required property"),
            "{report}"
        );
        assert!(report.contains("'statusCode' was unexpected"), "{report}");
    }

    #[test]
    fn a_component_that_the_panel_does_not_render_fails() {
        let report = failure(|| assert_custom_props(&panel(), "Notice", SCHEMA));
        assert!(report.contains("the panel renders no component `Notice`"), "{report}");
    }
}
