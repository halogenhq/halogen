use std::io::ErrorKind;
use std::path::PathBuf;

use laravel::str::Str;

use super::custom_props::{validator, violations};
use crate::AnyPanel;

/// Asserts that the props that `panel` gives each component that the asset modules of the plugin
/// `plugin` list are what the component's `resources/js/halogen/<name>.schema.json` describes, in
/// the plugin's crate: the props of its custom fields, columns and entries, whichever resource
/// renders them, and of its render hooks whose props are set once. The crate is `manifest_dir`, the
/// plugin's [`MANIFEST_DIR`](crate::Plugin::MANIFEST_DIR), or else the crate whose tests run. A
/// component with no schema there is left unchecked: a plugin of another crate without
/// `MANIFEST_DIR` keeps its schemas out of reach.
///
/// # Panics
///
/// When a schema can't be read or isn't a JSON Schema, and with every owner whose props a schema
/// doesn't describe, naming the component, the owner, each error's JSON pointer and its rule.
#[track_caller]
pub(super) fn assert_plugin_props<U>(plugin: &str, manifest_dir: Option<&str>, panel: &AnyPanel<U>) {
    let Some(root) = manifest_dir
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from))
    else {
        return;
    };
    let mut components: Vec<&str> = panel
        .assets
        .modules
        .iter()
        .filter(|module| module.plugin == Some(plugin))
        .flat_map(|module| module.components.iter().copied())
        .collect();
    components.sort_unstable();
    components.dedup();
    let mut problems = Vec::new();
    for component in components {
        let path = root.join(format!("resources/js/halogen/{}.schema.json", component.kebab()));
        let schema = match std::fs::read_to_string(&path) {
            Ok(schema) => schema,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => panic!(
                "the schema of `{component}`'s props at {} can't be read: {error}",
                path.display()
            ),
        };
        let validator = validator(component, &schema);
        for (owner, props) in panel.checks.props_of(component) {
            problems.extend(violations(&validator, &format!("`{component}` in {owner}"), props));
        }
    }
    assert!(
        problems.is_empty(),
        "the props of the `{plugin}` plugin's components aren't what their schemas describe:\n{}",
        problems.join("\n")
    );
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::{Path, PathBuf};

    use serde::Serialize;

    use super::assert_plugin_props;
    use crate::render_hook::{HookComponent, RenderHook};
    use crate::testing::FixtureUser;
    use crate::{AssetModule, CustomElements, Panel, Plugin, any_user, schema};

    /// A banner's props, whose Rust field `status_code` serializes as `statusCode`.
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct BannerProps {
        status_code: u16,
    }

    struct Banner;

    impl HookComponent for Banner {
        const COMPONENT: &'static str = "StatusBanner";
        type Props = BannerProps;
    }

    /// A plugin that shows the banner at the end of the sidebar's navigation, from a module of its
    /// own.
    #[derive(Default)]
    struct Banners;

    impl Plugin<FixtureUser> for Banners {
        const ID: &'static str = "banners";
        const SCHEMA: u32 = schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<FixtureUser>, _config: &()) -> Panel<FixtureUser> {
            panel
                .render_hook::<Banner>(RenderHook::SidebarNavEnd, BannerProps { status_code: 301 })
                .asset_module(
                    AssetModule::new::<CustomElements>("/build/banners.js")
                        .components([Banner::COMPONENT])
                        .schema(schema::VERSION),
                )
        }
    }

    /// The banner's schema, with `statusCode` of the type `type_`.
    fn schema(type_: &str) -> String {
        format!(
            r#"{{
                "$schema": "https://json-schema.org/draft/2020-12/schema",
                "type": "object",
                "properties": {{ "statusCode": {{ "type": "{type_}" }} }},
                "required": ["statusCode"],
                "additionalProperties": false
            }}"#
        )
    }

    /// A crate of the test's own in the system's temporary directory, with the banner's
    /// `status-banner.schema.json` when there is a `schema`.
    fn plugin_crate(test: &str, schema: Option<&str>) -> PathBuf {
        let root = std::env::temp_dir().join(format!("halogen-plugin-props-{}-{test}", std::process::id()));
        let schemas = root.join("resources/js/halogen");
        fs::create_dir_all(&schemas).expect("the crate's directory");
        if let Some(schema) = schema {
            fs::write(schemas.join("status-banner.schema.json"), schema).expect("the banner's schema");
        }
        root
    }

    /// The report of `panel`'s check against the schemas of the crate at `root`, if it fails.
    fn report(root: &Path, panel: Panel<FixtureUser>) -> Option<String> {
        let panel = panel.with_plugins(None);
        let checked = catch_unwind(AssertUnwindSafe(|| {
            assert_plugin_props("banners", root.to_str(), &panel);
        }));
        let _ = fs::remove_dir_all(root);
        checked
            .err()
            .map(|panic| panic.downcast_ref::<String>().cloned().unwrap_or_default())
    }

    fn panel() -> Panel<FixtureUser> {
        Panel::new(any_user::<FixtureUser>).plugin::<Banners>()
    }

    #[test]
    fn props_that_the_plugins_schema_describes_conform() {
        let root = plugin_crate("conform", Some(&schema("integer")));
        assert_eq!(report(&root, panel()), None);
    }

    #[test]
    fn a_prop_that_drifts_from_the_plugins_schema_fails_naming_the_component_the_pointer_and_the_rule() {
        let root = plugin_crate("drift", Some(&schema("string")));
        let report = report(&root, panel()).expect("a status code isn't a string");
        assert!(
            report.contains("the props of the `banners` plugin's components aren't what their schemas describe"),
            "{report}"
        );
        assert!(
            report.contains(
                "- `StatusBanner` in render hook `sidebarNavEnd` of the `banners` plugin, at `/statusCode`: 301 is not \
                 of type \"string\" (/properties/statusCode/type)"
            ),
            "{report}"
        );
    }

    #[test]
    fn a_component_without_a_schema_in_the_crate_is_left_unchecked() {
        let root = plugin_crate("unchecked", None);
        assert_eq!(report(&root, panel()), None);
    }

    #[test]
    fn a_component_of_the_hosts_modules_is_not_the_plugins() {
        let root = plugin_crate("host", Some(&schema("string")));
        let host = Panel::new(any_user::<FixtureUser>)
            .render_hook::<Banner>(RenderHook::SidebarNavStart, BannerProps { status_code: 302 })
            .asset_module(AssetModule::new::<CustomElements>("/build/host.js").components([Banner::COMPONENT]));
        assert_eq!(report(&root, host), None);
    }
}
