//! The panel's plugins: the Redirects plugin, as the magazine adds it, and the Headline notice plugin, the crate
//! `halogen-headline-notice` of the demo's workspace, conform to the plugin contract. The second's banner is on the edit
//! pages of posts, its asset module in the shell of the staff it shows to, and its Search Console link under the desk of
//! the Website cluster, which holds the first's pages. The plugin's code reads the value that the panel added. Misuse
//! that names the plugin fails at boot: the plugin added twice, a slug of the panel's that the plugin takes, and widgets
//! whose component none of the plugin's asset modules lists, whose fixtures are a plugin and a resource of this test.

use app::admin::dashboard::AdminDashboard;
use app::admin::navigation::WebsiteCluster;
use app::admin::resources::PostResource;
use app::admin::widgets::NextMeetupData;
use app::admin::{panel, redirects};
use app::models::{Category, CategoryPolicy, Publication, Role, User};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen::widgets::{Context, Widget, Widgets};
use halogen::{AssetModule, Panel, Plugin};
use halogen_react::React;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::boot_check::boot_report;
use crate::support::staff;

/// The plugin as the magazine adds it, over its posts.
type HeadlineNotice = halogen_headline_notice::HeadlineNotice<PostResource>;

#[test]
fn the_plugins_conform() {
    assert_plugin_conforms::<User, React>(redirects::redirects());
    assert_plugin_conforms::<User, React>(HeadlineNotice::default());
}

#[test]
fn the_plugin_added_twice_fails_the_boot_naming_it() {
    let report = boot_report(&panel().plugin::<HeadlineNotice>());
    assert!(
        report.contains("- the `headline-notice` plugin (HeadlineNotice) is added twice: add it once"),
        "{report}"
    );
}

/// Files categories under `website/redirects`, where the magazine files the Redirects plugin's list.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    tenant = Publication,
    tenant_ownership_relationship = Category::publication_id,
    user = User,
    slug = "redirects",
    cluster = WebsiteCluster
)]
impl halogen::ResourceHooks for CategoryRedirectResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

#[test]
fn a_slug_that_the_plugin_takes_fails_the_boot_naming_it() {
    assert_eq!(
        boot_report(&panel().resource::<CategoryRedirectResource>()),
        "the panel at `/admin` can't boot:
- CategoryRedirectResource and RedirectResource of the `redirects` plugin share the slug `website/redirects`, so only \
         the first would be reachable: give each its own"
    );
}

/// The next meetup above the categories, which the host's `NextMeetup` component renders.
#[derive(Widget)]
struct CategoriesMeetup;

impl Widget for CategoriesMeetup {
    type User = User;
    type Filters = ();
    type Content = NextMeetupData;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<NextMeetupData> {
        Ok(NextMeetupData::none())
    }
}

/// Files categories, with the next meetup above them.
#[halogen::resource(model = Category, policy = CategoryPolicy, tenant = Publication, tenant_ownership_relationship = Category::publication_id, user = User, slug = "meetup-categories")]
impl halogen::ResourceHooks for MeetupCategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<CategoriesMeetup>()
    }
}

/// A plugin that shows the next meetup on its dashboard and above its categories, with an asset module
/// that lists no component.
#[derive(Default)]
struct Meetups;

impl Plugin<User> for Meetups {
    const ID: &'static str = "meetups";
    const SCHEMA: u32 = halogen::schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        panel
            .dashboard::<AdminDashboard>()
            .resource::<MeetupCategoryResource>()
            .asset_module(AssetModule::new(React, "/build/meetups.js").schema(halogen::schema::VERSION))
    }
}

#[test]
fn a_widget_that_no_module_of_the_plugin_lists_fails_the_boot_naming_it() {
    let report = boot_report(&panel().plugin::<Meetups>());
    for owner in [
        "AdminDashboard's widget `next-meetup`",
        "MeetupCategoryResource's widget `categories-meetup`",
    ] {
        assert!(
            report.contains(&format!(
                "- the `meetups` plugin's {owner} renders the component `NextMeetup`, which its asset modules for \
                 the renderer `react` don't list"
            )),
            "{report}"
        );
    }
}

#[laravel::test]
async fn writers_read_the_banner_on_post_edit_pages_and_guests_get_none(app: Application) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;

    let dashboard = app.get("/admin/forge").acting_as_past_challenge(&author).await;
    let shell = dashboard.assert_halogen();
    shell.equals(
        "panel.renderHooks",
        json!([{
            "hook": "pageHeaderHeadingAfter",
            "component": "HeadlineNotice",
            "props": null,
            "propsKey": "0",
            "resources": ["posts"],
            "pages": ["Halogen/Resources/Edit"],
        }]),
    );
    // The host's module loads with every page, and each plugin's with the pages that show what it lists.
    let modules = shell
        .prop("panel.assetModules")
        .expect("the panel loads its asset modules");
    let listed: Vec<(&str, usize)> = modules
        .as_array()
        .into_iter()
        .flatten()
        .map(|module| {
            let components = module["components"].as_array().map_or(0, Vec::len);
            (module["url"].as_str().unwrap_or_default(), components)
        })
        .collect();
    assert!(
        matches!(
            listed[..],
            [(extensions, 0), (notice, 1), (photos, 1..), (emails, 1), (maps, 2), (barcodes, 3), (signature, 2)]
                if extensions.starts_with("/build/halogen-extensions/extensions.js?id=")
                    && notice.starts_with("http://localhost/vendor/headline-notice/headline-notice.js?id=")
                    && photos.starts_with("http://localhost/vendor/media-library-panel/media-library.js?id=")
                    && emails.starts_with("http://localhost/vendor/email-texts-panel/email-texts.js?id=")
                    && maps.starts_with("http://localhost/vendor/maps-panel/maps.js?id=")
                    && barcodes.starts_with("http://localhost/vendor/barcodes-panel/barcodes.js?id=")
                    && signature.starts_with("http://localhost/vendor/signature-panel/signature.js?id=")
        ),
        "{listed:?}"
    );

    // The page header's hooks are the staff's: the login page renders only the document's and the form's.
    app.get("/admin/login")
        .await
        .assert_halogen()
        .missing("panel.renderHooks");
    Ok(())
}

#[laravel::test]
async fn the_plugins_pages_file_in_the_cluster_and_the_link_under_its_desk(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let dashboard = app.get("/admin/forge").acting_as_past_challenge(&editor).await;
    let groups = dashboard
        .assert_halogen()
        .prop("panel.navigation")
        .cloned()
        .expect("the panel shares its navigation");
    let group_of = |label: &str| {
        groups
            .as_array()
            .into_iter()
            .flatten()
            .find(|group| {
                group["items"]
                    .as_array()
                    .is_some_and(|items| items.iter().any(|item| item["label"] == label))
            })
            .map(|group| group["label"].clone())
    };
    for label in ["Website", "Search Console"] {
        assert_eq!(group_of(label), Some(json!("Administration")), "{label}");
    }
    // The cluster's sub-navigation lists them, and the sidebar doesn't.
    for label in ["Redirects", "Missing pages"] {
        assert_eq!(group_of(label), None, "{label}");
    }
    Ok(())
}

#[laravel::test]
async fn the_plugins_code_reads_the_plugin_that_the_panel_added(_app: Application) -> laravel::Result<()> {
    halogen::plugin::<HeadlineNotice>().await?;
    let error = halogen::plugin::<Meetups>()
        .await
        .err()
        .expect("no panel adds the meetups plugin");
    assert!(
        error.to_string().contains("no panel has the plugin `Meetups`"),
        "{error}"
    );
    Ok(())
}

#[laravel::test]
async fn a_plugin_names_a_user_as_the_panels_user_menu_does(_app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    assert_eq!(halogen::user_name(&editor).await?, format!("{} (Editor)", editor.name));
    Ok(())
}
