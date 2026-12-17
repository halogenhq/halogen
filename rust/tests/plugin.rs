//! The Backup plugin conforms to the panel's plugin contract, and in an application of its own it shows the archives and
//! what is wrong with a destination, follows a backup to its end, keeps downloads and deletions to who may, and registers
//! laravel-backup beside another Spatie package. The tests run on SQLite, or on the database that `DATABASE_URL` names.

use std::fs::{self, File};
use std::path::PathBuf;

use halogen::action::DeleteAction;
use halogen::store::RecordStore;
use halogen::testing::prelude::*;
use halogen::testing::{FixtureUser, assert_plugin_conforms, plugin_app};
use halogen::{Cluster, Panel, Plugin, any_user};
use halogen_backup::spatie_backup::Config;
use halogen_backup::spatie_backup::events::BackupHasFailed;
use halogen_backup::{BackUpNow, BackupPlugin, BackupResource, DestinationCards, DownloadBackup, LastRun, MakeBackup};
use halogen_react::React;
use laravel::Application;
use laravel::config::filesystems::LocalDisk;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use laravel::{event, queue};
use spatie_package_tools::Package;

type Backups = BackupResource<FixtureUser>;

const OLD: &str = "2020-01-01-00-00-00.zip";
const NEW: &str = "2020-01-02-00-00-00.zip";

fn root() -> PathBuf {
    let root = std::env::temp_dir().join(format!("halogen-backup-{:?}", std::thread::current().id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("disk/shop")).expect("the disk");
    fs::create_dir_all(root.join("files")).expect("the files");
    fs::write(root.join("files/notes.txt"), "notes").expect("a file");
    root
}

fn archive(root: &std::path::Path, name: &str, size: u64) {
    let file = File::create(root.join("disk/shop").join(name)).expect("an archive");
    file.set_len(size).expect("its size");
}

fn create() -> Application {
    application(
        Panel::new(any_user::<FixtureUser>)
            .renderer::<React>()
            .plugin::<BackupPlugin>(),
    )
}

fn application(panel: Panel<FixtureUser>) -> Application {
    let root = root();
    archive(&root, OLD, 1024);
    // Sparse, so it takes no room. It's past what `storage::get` reads into memory.
    archive(&root, NEW, 64 * 1024 * 1024);
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_config(move |config, _| {
        config
            .filesystems
            .add_disk("backups", LocalDisk::new(root.join("disk")));
        let backup = config.section_mut::<Config>();
        backup.backup.name = "shop".into();
        backup.backup.source.databases = Some(Vec::new());
        backup.backup.source.files.include = vec![root.join("files")];
        backup.backup.temporary_directory = root.join("temporary");
        backup.backup.destination.disks = vec!["backups".into()];
        backup.monitor_backups[0].name = "shop".into();
        backup.monitor_backups[0].disks = vec!["backups".into()];
        backup.notifications.notifications.clear();
    });
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

/// Who makes, deletes and downloads the backups.
fn ada() -> FixtureUser {
    FixtureUser::new(1, "Ada")
}

/// Who sees them alone.
fn bao() -> FixtureUser {
    FixtureUser::new(2, "Bao")
}

fn key(name: &str) -> String {
    format!("backups:shop/{name}")
        .bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

async fn assert_last_run(app: &Application, texts: &[&str]) {
    let page = app
        .get("/admin/backups")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen();
    let run = page.widget_data::<LastRun<FixtureUser>>().await;
    let shown = format!(
        "{} {}",
        run.stats[0].value,
        run.stats[0].description.as_deref().unwrap_or_default()
    );
    for text in texts {
        assert!(shown.contains(text), "{shown}");
    }
}

struct Support;

impl Cluster for Support {
    const SLUG: &'static str = "support";

    fn title() -> halogen::i18n::Label {
        "Support".into()
    }
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<FixtureUser, React>(BackupPlugin::default());
    assert_plugin_conforms::<FixtureUser, React>(
        BackupPlugin::default()
            .navigation_group("Administration")
            .queue("backups"),
    );
    assert_plugin_conforms::<FixtureUser, React>(BackupPlugin::default().cluster::<Support>());
}

#[laravel::test(app = create)]
async fn the_list_has_the_archives_newest_first_and_the_card_says_what_is_wrong(app: Application) {
    let page = app
        .get("/admin/backups")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen();
    page.equals("records.data.0.name", NEW)
        .equals("records.data.1.name", OLD);
    let cards = page.widget_data::<DestinationCards<FixtureUser>>().await;
    assert_eq!(cards.stats[0].value, "2 backups");
    let description = cards.stats[0].description.as_deref().unwrap_or_default();
    assert!(description.contains("is too old"), "{description}");
}

#[laravel::test(app = create)]
async fn a_download_asks_for_the_password_and_for_the_ability(app: Application) {
    let panel = app.halogen::<FixtureUser>();
    panel
        .call_action::<Backups, DownloadBackup>(key(NEW), ())
        .acting_as(&bao())
        .await
        .assert_forbidden();
    panel
        .call_action::<Backups, DownloadBackup>(key(NEW), ())
        .acting_as(&ada())
        .await
        .assert_status(423);
    let started = panel
        .call_action::<Backups, DownloadBackup>(key(NEW), ())
        .acting_as(&ada())
        .with_password_confirmed(&ada())
        .header("x-inertia", "true")
        .await;
    started.assert_status(409);
    let link = started.header("x-inertia-location").expect("the link").to_owned();
    app.get(link.as_str()).acting_as(&bao()).await.assert_not_found();
    let file = app
        .get(link.as_str())
        .acting_as(&ada())
        .with_password_confirmed(&ada())
        .await;
    file.assert_ok().assert_download(NEW);
    assert_eq!(file.bytes().len(), 64 * 1024 * 1024);
    panel
        .call_action::<Backups, DownloadBackup>("6574632f706173737764", ())
        .acting_as(&ada())
        .with_password_confirmed(&ada())
        .await
        .assert_not_found();
}

#[laravel::test(app = create)]
async fn the_last_backup_of_a_destination_stays(app: Application) -> laravel::Result<()> {
    let panel = app.halogen::<FixtureUser>();
    let denied = [(NEW, ada()), (OLD, bao())];
    for (name, user) in denied {
        panel
            .call_action::<Backups, DeleteAction>(key(name), ())
            .acting_as(&user)
            .await
            .assert_forbidden();
    }
    panel
        .call_action::<Backups, DeleteAction>(key(OLD), ())
        .acting_as(&ada())
        .await
        .assert_redirect();
    let disk = laravel::storage::disk("backups")?;
    assert!(!disk.exists(&format!("shop/{OLD}")).await?);
    assert!(disk.exists(&format!("shop/{NEW}")).await?);
    let store = halogen_backup::Backups;
    assert!(!RecordStore::<FixtureUser>::exists(&store, &key(OLD)).await?);
    assert!(RecordStore::<FixtureUser>::exists(&store, &key(NEW)).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn back_up_now_is_queued_once_and_followed_to_its_end(app: Application) -> laravel::Result<()> {
    let panel = app.halogen::<FixtureUser>();
    let queue = queue::fake();
    panel
        .call_resource_action::<Backups, BackUpNow>(())
        .acting_as(&bao())
        .await
        .assert_forbidden();
    for _ in 0..2 {
        panel
            .call_resource_action::<Backups, BackUpNow>(())
            .acting_as(&ada())
            .await;
    }
    queue.assert_pushed_times::<MakeBackup>(1);
    assert_last_run(&app, &["Waiting for a worker", "By Ada"]).await;
    drop(queue);

    MakeBackup { by: "Ada".into() }.dispatch_sync().await?;
    assert_last_run(&app, &["Finished"]).await;
    let page = app
        .get("/admin/backups")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen();
    let cards = page.widget_data::<DestinationCards<FixtureUser>>().await;
    assert_eq!(cards.stats[0].value, "3 backups");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_scheduled_run_that_fails_shows_why(app: Application) -> laravel::Result<()> {
    event::dispatch(BackupHasFailed {
        disk_name: None,
        backup_name: Some("shop".into()),
        error: "pg_dump isn't installed".into(),
    })
    .await?;
    assert_last_run(&app, &["pg_dump isn't installed"]).await;
    Ok(())
}

/// The settings of the other package.
#[derive(Clone, Debug, PartialEq)]
struct OtherConfig(&'static str);

/// Another plugin whose service provider is a package of Spatie's tools, as laravel-backup's is.
#[derive(Default)]
struct OtherPackage;

impl Plugin<FixtureUser> for OtherPackage {
    const ID: &'static str = "other";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(Package::new("other").config_defaults(OtherConfig("other")));
    }

    fn register(&self, panel: Panel<FixtureUser>, _config: &()) -> Panel<FixtureUser> {
        panel
    }
}

/// The application whose panel adds the other plugin first, since Laravel keeps the first provider of a type.
fn create_beside_another_package() -> Application {
    application(
        Panel::new(any_user::<FixtureUser>)
            .renderer::<React>()
            .plugin::<OtherPackage>()
            .plugin::<BackupPlugin>(),
    )
}

#[laravel::test(app = create_beside_another_package)]
async fn laravel_backup_registers_beside_another_spatie_package(app: Application) {
    assert_eq!(app.config().get::<OtherConfig>(), Some(&OtherConfig("other")));
    assert!(app.config().get::<Config>().is_some());
    app.command("backup:list")
        .await
        .assert_successful()
        .assert_output_contains(r#""backup_name": "shop""#);
}
