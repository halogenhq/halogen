use serde::Serialize;
use serde_json::Value;

use super::FixtureNotification;
use crate::{Admin, Panel, PanelId, PanelUser, Plugin, Renderer, any_user, schema};

/// Asserts that `plugin`, as the host configures it, conforms to the panel's contract in a panel
/// [`Admin`](crate::Admin) of its own, without tenants, as [`assert_plugin_conforms_in`] checks it in
/// the panel that a test builds. The panel shows [`FixtureNotification`]s, as a panel with a queued
/// action must.
///
/// ```ignore
/// #[test]
/// fn the_redirects_plugin_conforms() {
///     let redirects = Redirects::default().navigation_group(Desk::Administration);
///     halogen::testing::assert_plugin_conforms::<User, MyRenderer>(redirects);
/// }
/// ```
///
/// # Panics
///
/// With what doesn't conform, as [`assert_plugin_conforms_in`] does.
#[track_caller]
pub fn assert_plugin_conforms<U, R>(plugin: impl Plugin<U>)
where
    U: PanelUser,
    R: Renderer,
{
    in_a_panel_of_its_own::<_, R, _>(plugin);
}

#[track_caller]
fn in_a_panel_of_its_own<P, R, U>(plugin: P)
where
    P: Plugin<U>,
    R: Renderer,
    U: PanelUser,
{
    let panel = Panel::new(any_user)
        .database_notifications::<FixtureNotification>()
        .plugin_with(plugin);
    assert_plugin_conforms_in::<P, R, U, Admin>(panel);
}

/// Asserts that the plugin `P`, as `panel` adds it, conforms to the panel's contract: its bundle was
/// built for this Halogen's [`schema::VERSION`], as its `SCHEMA` and each of its asset modules say, the
/// panel boots with it on the renderer `R` and with its default config section, with every component
/// that it renders listed by one of its asset modules, and the schema of each resource and render hook
/// reads back as the schema types that the renderer is generated from. With the `contract-checks`
/// feature, the props that the panel gives each component of the plugin's modules, set once, must
/// be what its `resources/js/halogen/<name>.schema.json` in the plugin's crate describes (see
/// [`Plugin::MANIFEST_DIR`]).
///
/// The panel is the one a test builds, of any ID, with the tenants, the resources and the pages that the
/// plugin needs, or the application's own, and it adds the plugin itself:
///
/// ```ignore
/// #[test]
/// fn the_board_conforms_in_the_portal() {
///     let portal = Panel::new(any_user::<User>)
///         .id::<Write>()
///         .tenant::<Publication>()
///         .plugin_with(Announcements::<PostResource>::default().limit(5));
///     halogen::testing::assert_plugin_conforms_in::<Announcements<PostResource>, MyRenderer, _, _>(portal);
/// }
/// ```
///
/// # Panics
///
/// When the panel doesn't add the plugin, and with what doesn't conform: the boot's report of every
/// problem, the schema that doesn't read back, or the props that their schemas don't describe, by
/// component, JSON pointer and rule.
#[track_caller]
pub fn assert_plugin_conforms_in<P, R, U, I>(panel: Panel<U, I>)
where
    P: Plugin<U, I>,
    R: Renderer,
    U: PanelUser,
    I: PanelId,
{
    assert!(
        P::SCHEMA == schema::VERSION,
        "the `{}` plugin was built for schema version {}, but this Halogen's is version {}",
        P::ID,
        P::SCHEMA,
        schema::VERSION,
    );
    let panel = panel.renderer::<R>().with_plugins(None);
    if let Err(error) = panel.check() {
        panic!("{error}");
    }
    assert!(
        panel.has_plugin::<P>(),
        "the panel `{}` doesn't add the `{}` plugin: add it as the host does, with `.plugin_with(..)`",
        I::ID,
        P::ID,
    );
    for resource in &panel.resources {
        reads_back::<schema::Resource>(
            P::ID,
            &format!("the `{}` resource", resource.identity().slug()),
            &resource.schema().declared(),
        );
    }
    for hook in &panel.assets.render_hooks {
        let owner = format!("the render hook of `{}`", hook.item.component);
        reads_back::<schema::RenderHookComponent>(P::ID, &owner, &hook.item);
    }
    #[cfg(feature = "contract-checks")]
    super::plugin_props::assert_plugin_props(P::ID, P::MANIFEST_DIR, &panel);
}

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

#[cfg(test)]
mod tests {
    use std::marker::PhantomData;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use laravel::auth::Access;
    use laravel::routing::RouteModel;
    use laravel::url::RouteParam;

    use super::*;
    use crate::form::Form;
    use crate::macro_support::HasKey;
    use crate::renderer::fixture::Fixture;
    use crate::testing::FixtureUser;
    use crate::{HasTenants, Page, PanelPage, Tenant};

    struct Write;

    impl PanelId for Write {
        const ID: &'static str = "write";
    }

    #[derive(Clone, Debug, Serialize)]
    struct Publication {
        id: i64,
        slug: &'static str,
    }

    const FORGE: Publication = Publication { id: 1, slug: "forge" };

    impl RouteModel for Publication {
        const PARAMETER: &'static str = "tenant";
        type Key = String;

        async fn find(slug: String) -> laravel::Result<Option<Self>> {
            Ok((slug == FORGE.slug).then_some(FORGE))
        }
    }

    impl RouteParam for Publication {
        fn to_route_param(&self) -> String {
            self.slug.to_owned()
        }
    }

    impl HasKey for Publication {
        type Key = i64;

        const KEY_COLUMN: &'static str = "id";
    }

    impl Tenant for Publication {
        fn name(&self) -> String {
            "The Forge".to_owned()
        }
    }

    impl HasTenants<Publication> for FixtureUser {
        async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
            Ok(vec![FORGE])
        }

        async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
            Ok(publication.id == FORGE.id)
        }
    }

    struct Masthead<U>(PhantomData<fn() -> U>);

    impl<U: PanelUser> PanelPage for Masthead<U> {
        type User = U;
        const SLUG: &'static str = "masthead";

        fn title() -> crate::i18n::Label {
            "Masthead".into()
        }
    }

    impl<U: PanelUser> Page for Masthead<U> {
        type Data = ();

        async fn authorize(_user: &U) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        fn components(form: Form<()>) -> Form<()> {
            form
        }
    }

    struct Mastheads<H>(PhantomData<fn() -> H>);

    impl<H> Default for Mastheads<H> {
        fn default() -> Self {
            Self(PhantomData)
        }
    }

    impl<U, I, H> Plugin<U, I> for Mastheads<H>
    where
        U: PanelUser,
        I: PanelId,
        H: Page<User = U> + 'static,
    {
        const ID: &'static str = "mastheads";
        const SCHEMA: u32 = schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<U, I>, _config: &()) -> Panel<U, I> {
            panel.page::<Masthead<U>>().page::<H>()
        }
    }

    struct Colophon;

    impl PanelPage for Colophon {
        type User = FixtureUser;
        const SLUG: &'static str = "colophon";

        fn title() -> crate::i18n::Label {
            "Colophon".into()
        }
    }

    impl Page for Colophon {
        type Data = ();

        async fn authorize(_user: &FixtureUser) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        fn components(form: Form<()>) -> Form<()> {
            form
        }
    }

    #[test]
    fn a_plugin_conforms_in_a_panel_of_any_id_and_tenant() {
        assert_plugin_conforms::<FixtureUser, Fixture>(Mastheads::<Colophon>::default());
        let portal = Panel::new(any_user::<FixtureUser>)
            .id::<Write>()
            .path("/write")
            .tenant::<Publication>()
            .plugin::<Mastheads<Colophon>>();
        assert_plugin_conforms_in::<Mastheads<Colophon>, Fixture, _, _>(portal);
    }

    #[test]
    fn a_plugin_that_doesnt_boot_in_the_tests_panel_doesnt_conform() {
        let slug_taken = Panel::new(any_user::<FixtureUser>)
            .id::<Write>()
            .page::<Masthead<FixtureUser>>()
            .plugin::<Mastheads<Colophon>>();
        let failed = catch_unwind(AssertUnwindSafe(|| {
            assert_plugin_conforms_in::<Mastheads<Colophon>, Fixture, _, _>(slug_taken);
        }))
        .expect_err("a page registered twice doesn't boot");
        let report = failed.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(report.contains("masthead"), "{report}");
    }

    #[test]
    fn a_plugin_that_the_panel_doesnt_add_doesnt_conform() {
        let failed = catch_unwind(AssertUnwindSafe(|| {
            assert_plugin_conforms_in::<Mastheads<Colophon>, Fixture, _, _>(Panel::new(any_user::<FixtureUser>));
        }))
        .expect_err("the panel has no such plugin");
        let report = failed.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(
            report.contains("the panel `admin` doesn't add the `mastheads` plugin"),
            "{report}"
        );
    }

    #[test]
    fn a_plugin_is_checked_with_the_value_that_the_host_configures() {
        struct Status {
            url: Option<&'static str>,
        }
        impl<U: PanelUser, I: PanelId> Plugin<U, I> for Status {
            const ID: &'static str = "status";
            const SCHEMA: u32 = schema::VERSION;
            type Config = ();

            fn register(&self, panel: Panel<U, I>, _config: &()) -> Panel<U, I> {
                let item = crate::NavigationItem::new("Status");
                panel.navigation_item(match self.url {
                    Some(url) => item.url(url),
                    None => item,
                })
            }
        }
        assert_plugin_conforms::<FixtureUser, Fixture>(Status { url: Some("/status") });
        let failed = catch_unwind(AssertUnwindSafe(|| {
            assert_plugin_conforms::<FixtureUser, Fixture>(Status { url: None });
        }))
        .expect_err("an item without a URL doesn't boot");
        let report = failed.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(
            report.contains("the `status` plugin: a navigation item has no URL"),
            "{report}"
        );
    }
}
