use laravel::auth::Authenticatable;
use serde::Serialize;
use serde_json::Value;

use crate::{Panel, Plugin, Renderer, any_user, schema};

/// Asserts that the plugin `P` conforms to the panel's contract: its bundle was built for this
/// Halogen's [`schema::VERSION`], as its `SCHEMA` and each of its asset modules say, it boots in a
/// panel of its own with the renderer `R` and its default config section, with every component that
/// it renders listed by one of its asset modules, and the schema of each of its resources and render
/// hooks reads back as the schema types that the renderer is generated from.
///
/// ```ignore
/// #[test]
/// fn the_redirects_plugin_conforms() {
///     halogen::testing::assert_plugin_conforms::<User, Redirects, R>();
/// }
/// ```
///
/// # Panics
///
/// With what doesn't conform: the boot's report of every problem, or the schema that doesn't read
/// back.
#[track_caller]
pub fn assert_plugin_conforms<U, P, R>()
where
    U: Authenticatable + Serialize,
    P: Plugin<U> + Default,
    R: Renderer,
{
    assert!(
        P::SCHEMA == schema::VERSION,
        "the `{}` plugin was built for schema version {}, but this Halogen's is version {}",
        P::ID,
        P::SCHEMA,
        schema::VERSION,
    );
    let panel = Panel::<U>::new(any_user)
        .renderer::<R>()
        .plugin::<P>()
        .with_plugins(None);
    if let Err(error) = panel.check() {
        panic!("{error}");
    }
    for resource in &panel.resources {
        reads_back::<schema::Resource>(
            P::ID,
            &format!("the `{}` resource", resource.identity().slug()),
            &resource.schema().declared(),
        );
    }
    for hook in &panel.render_hooks {
        let owner = format!("the render hook of `{}`", hook.item.component);
        reads_back::<schema::RenderHookComponent>(P::ID, &owner, &hook.item);
    }
}

/// Asserts that `schema` serializes to JSON that deserializes as `T` and serializes back unchanged.
#[track_caller]
fn reads_back<T: Serialize + serde::de::DeserializeOwned>(plugin: &str, owner: &str, schema: &impl Serialize) {
    let json = serde_json::to_value(schema)
        .unwrap_or_else(|error| panic!("the `{plugin}` plugin's {owner} doesn't serialize: {error}"));
    let read: T = serde_json::from_value(json.clone())
        .unwrap_or_else(|error| panic!("the `{plugin}` plugin's {owner} doesn't read back: {error}"));
    let again: Value = serde_json::to_value(read).unwrap_or_default();
    assert!(
        again == json,
        "the `{plugin}` plugin's {owner} reads back changed:\n{json:#}\nreads back as\n{again:#}",
    );
}
