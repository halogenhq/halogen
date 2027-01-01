//! The plugin conforms to the panel's plugin contract, names its abilities as the Go module does and brings Spatie's
//! library beside another Spatie package, and its Media page lists every collection's media, downloads, renames,
//! regenerates and deletes them for a user who may, in a panel with tenants once the host lets it cross them.

use std::collections::BTreeMap;

use halogen::action::DeleteAction;
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen::{AbilitySubject, AnyPanel, Cluster, HasTenants, Panel, Plugin, Tenant, any_user, i18n::Label};
use halogen_media_library::spatie_medialibrary::{Config, Media, MediaLibrary, MediaRecord, ModelRef};
use halogen_media_library::{
    CheckUser, DownloadMedia, EditMedia, EditMediaInput, MediaLibraryPlugin, MediaResource, RegenerateConversions,
    RegenerateMedia,
};
use halogen_react::React;
use laravel::Application;
use laravel::config::filesystems::LaravelCloudDisk;
use laravel::lang;
use laravel::model::model;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;

pub mod support;

use support::{Meetup, User, ada, bao, cam, configure, create, meetup, panel};

type MediaPage = MediaResource<User>;

struct Events;

impl Cluster for Events {
    const SLUG: &'static str = "events";

    fn title() -> Label {
        "Events".into()
    }
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<CheckUser, React>(MediaLibraryPlugin::default());
    assert_plugin_conforms::<CheckUser, React>(
        MediaLibraryPlugin::default()
            .navigation_group("Events")
            .navigation_label("Meetup photos")
            .preview("thumb"),
    );
    assert_plugin_conforms::<CheckUser, React>(MediaLibraryPlugin::default().cluster::<Events>());
}

/// The abilities that a role grants, by the names that the Go module's test expects too.
#[laravel::test(app = create)]
async fn the_panel_lists_the_plugin_s_abilities_by_name(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel<User>>().await?;
    let mut listed = BTreeMap::<String, Vec<(String, bool)>>::new();
    for ability in panel.abilities() {
        let AbilitySubject::Resource(slug) = ability.subject() else {
            panic!("{} guards {:?}", ability.ability().name(), ability.subject());
        };
        if slug == "media-library" {
            assert_eq!(ability.label(), "media");
        }
        let (name, takes_record) = (ability.ability().name(), ability.ability().takes_record());
        listed.entry(slug.clone()).or_default().push((name, takes_record));
    }
    let media = [
        ("MediaPolicy::view_any", false),
        ("MediaPolicy::create", false),
        ("MediaPolicy::view", true),
        ("MediaPolicy::update", true),
        ("MediaPolicy::delete", true),
        ("DownloadMedia::authorize", true),
        ("EditMedia::authorize", true),
        ("RegenerateConversions::authorize", true),
    ];
    // The meetups' own policy alone: the field and the image column check nothing of their own.
    let meetups = [
        ("MeetupPolicy::view_any", false),
        ("MeetupPolicy::create", false),
        ("MeetupPolicy::view", true),
        ("MeetupPolicy::update", true),
        ("MeetupPolicy::delete", true),
    ];
    let expected = [("media-library", &media[..]), ("meetups", &meetups[..])].map(|(slug, abilities)| {
        let abilities = abilities
            .iter()
            .map(|&(name, takes_record)| (name.to_owned(), takes_record));
        (slug.to_owned(), abilities.collect())
    });
    assert_eq!(listed, BTreeMap::from(expected));
    Ok(())
}

struct OtherPackage;

// laravel-rust registers a provider that another adds once for each type.
fn beside_another_spatie_package() -> Application {
    configure(panel(MediaLibraryPlugin::default()))
        .with_providers(|providers| {
            providers.add(spatie_package_tools::Package::<OtherPackage>::new("other"));
        })
        .create()
}

#[laravel::test(app = beside_another_spatie_package)]
async fn spatie_s_library_registers_beside_another_spatie_package(app: Application) -> laravel::Result<()> {
    assert_eq!(MediaRecord::query().count().await?, 0);
    laravel::resolve::<MediaLibrary>().await?;
    app.command("media-library:clear --force")
        .await
        .assert_successful()
        .assert_output_contains("0 media deleted");
    Ok(())
}

fn on_a_bucket() -> Application {
    configure(panel(MediaLibraryPlugin::default()).content_security_policy_disk("scans"))
        .with_env("MEDIA_DISK", "photos")
        .with_env("MEDIA_CONVERSIONS_DISK", "thumbs")
        .with_config(|config, _| {
            for name in ["photos", "thumbs", "scans"] {
                let bucket = LaravelCloudDisk::new(name, format!("https://{name}.r2.example.com"), "key", "secret");
                config.filesystems.add_disk(name, bucket);
            }
        })
        .create()
}

#[laravel::test(app = on_a_bucket)]
async fn the_panel_allows_the_addresses_of_spatie_s_disks_beside_the_host_s(app: Application) {
    let page = app.get("/admin").acting_as(&ada()).await;
    let policy = page.header("content-security-policy").expect("the panel's policy");
    for disk in ["photos", "thumbs", "scans"] {
        let address = format!("https://{disk}.r2.example.com");
        assert_eq!(policy.matches(&address).count(), 2, "images and media: {policy}");
    }
}

fn in_a_directory_of_its_own() -> Application {
    let base = std::env::temp_dir().join(format!("halogen-media-library-lang-{}", std::process::id()));
    configure(panel(MediaLibraryPlugin::default()))
        .with_env("APP_BASE_PATH", base.to_string_lossy())
        .create()
}

#[laravel::test(app = in_a_directory_of_its_own)]
async fn a_community_s_language_file_holds_the_plugin_s_texts(app: Application) -> laravel::Result<()> {
    app.command("halogen:lang es").await.assert_successful();
    let base = laravel::config().app.base_path.clone();
    let written: BTreeMap<String, serde_json::Value> =
        serde_json::from_slice(&std::fs::read(base.join("lang/es.json"))?)?;
    std::fs::remove_dir_all(&base)?;
    assert_eq!(written["Video"], "Vídeo", "Vietnamese writes it as English does");
    assert!(!written.contains_key("No archives"), "a text of another plugin");
    Ok(())
}

// A PNG image of one transparent pixel.
const PIXEL: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00,
    0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49,
    0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0d, 0x0a, 0x2d, 0xb4, 0x00, 0x00,
    0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// A photo of a meetup, added as an application's own code adds one.
async fn photo(meetup: &Meetup, name: &str) -> laravel::Result<Media> {
    let library = laravel::resolve::<MediaLibrary>().await?;
    Ok(library
        .add_media_from_bytes(&ModelRef::from_model(meetup)?, name, PIXEL)
        .to_media_collection("photos", None)
        .await?)
}

#[laravel::test(app = create)]
async fn the_media_page_lists_every_collection_for_whoever_may_see_it(app: Application) -> laravel::Result<()> {
    let meetup = meetup("Rust meetup").await?;
    photo(&meetup, "stage.png").await?;
    photo(&meetup, "crowd.png").await?;

    app.halogen::<User>()
        .index::<MediaPage>()
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("records.data.0.name", "crowd")
        .equals("records.data.0.owner", "Rust meetup")
        .equals("records.data.0.collection", "photos")
        .equals("records.data.0.kind", "image")
        .equals("records.data.1.name", "stage");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_media_page_names_and_links_the_owner_for_whoever_may_read_it(app: Application) -> laravel::Result<()> {
    let open = meetup("Rust meetup").await?;
    let secret = meetup("Secret meetup").await?;
    photo(&open, "stage.png").await?;
    photo(&secret, "crowd.png").await?;
    let url = |meetup: &Meetup| format!("http://localhost/admin/meetups/{}", meetup.id);

    app.halogen::<User>()
        .index::<MediaPage>()
        .acting_as(&bao())
        .await
        .assert_halogen()
        .equals("records.data.0.owner", "Secret meetup")
        .equals("records.data.0.$cells.owner.description", "meetup")
        .equals("records.data.0.$cells.owner.url", url(&secret) + "/edit")
        .equals("records.data.1.owner", "Rust meetup")
        .equals("records.data.1.$cells.owner.url", url(&open) + "/edit");

    app.halogen::<User>()
        .index::<MediaPage>()
        .acting_as(&cam())
        .await
        .assert_halogen()
        .equals("records.data.0.owner", "meetup")
        .equals("records.data.0.$cells.owner.description", secret.id.to_string())
        .missing("records.data.0.$cells.owner.url")
        .equals("records.data.1.owner", "Rust meetup")
        .equals("records.data.1.$cells.owner.url", url(&open));
    Ok(())
}

/// A poster of a meetup, in a collection of its own.
async fn poster(meetup: &Meetup, name: &str) -> laravel::Result<Media> {
    let library = laravel::resolve::<MediaLibrary>().await?;
    Ok(library
        .add_media_from_bytes(&ModelRef::from_model(meetup)?, name, PIXEL)
        .to_media_collection("posters", None)
        .await?)
}

#[laravel::test(app = create)]
async fn the_media_page_filters_by_the_owner_types_and_collections_that_its_media_have(
    app: Application,
) -> laravel::Result<()> {
    let meetup = meetup("Rust meetup").await?;
    photo(&meetup, "stage.png").await?;
    poster(&meetup, "poster.png").await?;

    let page = app
        .halogen::<User>()
        .index::<MediaPage>()
        .acting_as(&bao())
        .await
        .assert_halogen();
    let options = |name: &str| {
        page.prop("filters")
            .and_then(|filters| filters.as_array())
            .and_then(|filters| filters.iter().find(|filter| filter["name"] == name))
            .map(|filter| filter["options"].clone())
    };
    assert_eq!(options("owner_type"), Some(serde_json::json!({ "meetup": "meetup" })));
    assert_eq!(
        options("collection"),
        Some(serde_json::json!({ "photos": "photos", "posters": "posters" }))
    );

    app.halogen::<User>()
        .filter_named("collection", "posters")
        .index::<MediaPage>()
        .acting_as(&bao())
        .await
        .assert_halogen()
        .equals("records.data.0.name", "poster")
        .missing("records.data.1");
    Ok(())
}

#[laravel::test(app = create)]
async fn whoever_manages_the_library_renames_and_deletes(app: Application) -> laravel::Result<()> {
    let meetup = meetup("Rust meetup").await?;
    let stage = photo(&meetup, "stage.png").await?;
    let panel = app.halogen::<User>();
    let rename = || EditMediaInput {
        name: "The stage".into(),
        texts: None,
    };

    panel
        .call_action::<MediaPage, EditMedia<User>>(stage.id, rename())
        .acting_as(&bao())
        .await
        .assert_forbidden();
    panel
        .call_action::<MediaPage, DeleteAction>(stage.id, ())
        .acting_as(&bao())
        .await
        .assert_forbidden();

    panel
        .call_action::<MediaPage, EditMedia<User>>(stage.id, rename())
        .acting_as(&ada())
        .await;
    let library = laravel::resolve::<MediaLibrary>().await?;
    assert_eq!(library.find(stage.id).await?.name, "The stage");

    panel
        .call_action::<MediaPage, DeleteAction>(stage.id, ())
        .acting_as(&ada())
        .await
        .assert_redirect();
    assert!(MediaRecord::query().find(stage.id).await?.is_none());
    assert!(!storage::disk("public")?.exists(&stage.original_path).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn an_original_downloads_and_its_conversions_regenerate_on_the_queue(app: Application) -> laravel::Result<()> {
    let meetup = meetup("Rust meetup").await?;
    let stage = photo(&meetup, "stage.png").await?;
    let panel = app.halogen::<User>();

    let started = panel
        .call_action::<MediaPage, DownloadMedia<User>>(stage.id, ())
        .acting_as(&bao())
        .header("x-inertia", "true")
        .await;
    started.assert_status(409);
    let link = started.header("x-inertia-location").expect("the link").to_owned();
    app.get(link.as_str())
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_download("stage.png");

    let queue = queue::fake();
    panel
        .call_action::<MediaPage, RegenerateConversions<User>>(stage.id, ())
        .acting_as(&bao())
        .await
        .assert_forbidden();
    panel
        .call_action::<MediaPage, RegenerateConversions<User>>(stage.id, ())
        .acting_as(&ada())
        .await;
    queue.assert_pushed_times::<RegenerateMedia>(1);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_user_regenerates_a_media_s_conversions_three_times_an_hour(app: Application) -> laravel::Result<()> {
    let meetup = meetup("Rust meetup").await?;
    let stage = photo(&meetup, "stage.png").await?;
    let panel = app.halogen::<User>();
    let regenerate = || {
        panel
            .call_action::<MediaPage, RegenerateConversions<User>>(stage.id, ())
            .acting_as(&ada())
    };

    let queue = queue::fake();
    for _ in 0..3 {
        regenerate().await;
    }
    regenerate().await.assert_status(429);
    queue.assert_pushed_times::<RegenerateMedia>(3);
    Ok(())
}

/// A team of a panel's tenants, whose media Spatie's table doesn't tell apart.
#[model]
pub struct Team {
    pub id: i64,
    pub name: String,
}

impl Tenant for Team {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl HasTenants<Team> for User {
    async fn tenants(&self) -> laravel::Result<Vec<Team>> {
        Ok(Vec::new())
    }

    async fn can_access_tenant(&self, _team: &Team) -> laravel::Result<bool> {
        Ok(false)
    }
}

#[laravel::test(app = create)]
async fn a_panel_with_tenants_boots_the_media_page_once_the_host_lets_it_cross_them(_app: Application) {
    let panel = Panel::new(any_user::<User>).tenant::<Team>();
    let panel: &AnyPanel<User> = &panel;
    let boot = |plugin: MediaLibraryPlugin| async move {
        <MediaLibraryPlugin as Plugin<User>>::boot(&plugin, panel, &Config::default()).await
    };

    let error = boot(MediaLibraryPlugin::default())
        .await
        .expect_err("the Media page would cross the tenants");
    assert!(
        error
            .to_string()
            .contains("`MediaLibraryPlugin::default().across_tenants()`"),
        "{error}"
    );
    boot(MediaLibraryPlugin::default().across_tenants())
        .await
        .expect("the host lets the Media page cross them");
    boot(MediaLibraryPlugin::default().without_media_page())
        .await
        .expect("the panel has no Media page");
}

#[laravel::test(app = create)]
async fn the_plugin_brings_its_vietnamese(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        lang::set_locale("vi");
        assert_eq!(lang::get!("Media"), "Thư viện tệp");
        Ok(())
    })
    .await
}
