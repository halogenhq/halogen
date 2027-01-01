//! The Backup plugin conforms to the panel's plugin contract and names its abilities as the Go module does, and in an
//! application of its own it shows the archives and what is wrong with each destination, makes a backup on its queue one
//! at a time, keeps downloads and deletions to who may, and registers laravel-backup beside another Spatie package. The
//! tests run on SQLite, or on the database that `DATABASE_URL` names.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::Duration;

use halogen::action::DeleteAction;
use halogen::store::RecordStore;
use halogen::testing::prelude::*;
use halogen::testing::{FixtureNotification, assert_plugin_conforms, plugin_app};
use halogen::{AbilitySubject, Cluster, Notification, Panel, Plugin, Status, any_user};
use halogen_backup::spatie_backup::Config;
use halogen_backup::spatie_backup::commands::BackupManager;
use halogen_backup::spatie_backup::events::BackupHasFailed;
use halogen_backup::spatie_backup::monitor::MaximumAgeInDays;
use halogen_backup::{
    BackUpNow, Backup, BackupResource, BackupUser, CheckUser, DestinationCards, DownloadArchive, LastRun,
};
use halogen_react::React;
use hmac::{Hmac, KeyInit, Mac};
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::axum::body::Body;
use laravel::config::filesystems::LocalDisk;
use laravel::db::Json;
use laravel::foundation::{ApplicationBuilder, Providers};
use laravel::hash::PasswordHash;
use laravel::http::{Next, Request, Response, header, middleware};
use laravel::lang;
use laravel::model::{create, model};
use laravel::str::Ulid;
use laravel::stream::StreamExt;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::{cache, event, notification, queue};
use serde::Serialize;
use sha2::Sha256;
use spatie_package_tools::Package;
use tokio::sync::Mutex;

laravel::db::migrations!(fn migrations = "tests/database/migrations");

type Backups = BackupResource<Member>;
type StaffBackups = BackupResource<Staffer>;

const OLD: &str = "2020-01-01-00-00-00.zip";
const NEW: &str = "2020-01-02-00-00-00.zip";

fn root() -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "halogen-backup-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("disk/shop")).expect("the disk");
    fs::create_dir_all(root.join("files")).expect("the files");
    fs::write(root.join("files/notes.txt"), "notes").expect("a file");
    root
}

// Sparse, so it takes no room.
fn archive(root: &Path, name: &str, size: u64) {
    let file = File::create(root.join("disk/shop").join(name)).expect("an archive");
    file.set_len(size).expect("its size");
}

fn create() -> Application {
    application(panel().plugin::<Backup>())
}

// A panel with a queued action keeps database notifications, here the test kit's.
fn panel() -> Panel<Member> {
    Panel::new(any_user::<Member>)
        .renderer::<React>()
        .database_notifications::<FixtureNotification>()
}

// A run reads its user again by key, so its tests run on a model of the staff, with notifications of their own.
fn create_for_runs() -> Application {
    application(
        Panel::new(any_user::<Staffer>)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .plugin::<Backup>(),
    )
}

// laravel-backup builds a manager for each run, and a test that holds a run up shares its own.
fn create_for_runs_of_a_second() -> Application {
    builder(
        Panel::new(any_user::<Staffer>)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .plugin_with(Backup::default().timeout(1.second())),
    )
    .with_services(|services| {
        services.singleton(async |_| Ok(Mutex::new(BackupManager::from_framework()?)));
    })
    .create()
}

fn application<U: BackupUser>(panel: Panel<U>) -> Application {
    builder(panel).create()
}

// laravel-backup's age check under a name of the application's own, which finds every archive too old, in the binding
// of the manager where an application registers its checks.
fn create_with_a_check_of_its_own() -> Application {
    builder(panel().plugin::<Backup>())
        .with_services(|services| {
            services.bind(async |_| {
                let mut manager = BackupManager::from_framework()?;
                manager.checks.insert("Fresh".into(), Box::new(MaximumAgeInDays));
                manager.config.monitor_backups[0]
                    .health_checks
                    .insert("Fresh".into(), 0.0);
                Ok(Mutex::new(manager))
            });
        })
        .create()
}

// A run that writes to the disk that is a file, which fails.
fn create_for_runs_that_fail() -> Application {
    builder(
        Panel::new(any_user::<Staffer>)
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .plugin::<Backup>(),
    )
    .with_config(|config, _| config.section_mut::<Config>().backup.destination.disks = vec!["broken".into()])
    .create()
}

// The newest archive is a tebibyte, which no download buffers in time, and a second destination's disk is a file,
// which can't be listed.
fn builder<U: BackupUser>(panel: Panel<U>) -> ApplicationBuilder {
    let root = root();
    archive(&root, OLD, 1024);
    archive(&root, NEW, 1 << 40);
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel)
        .with_env("APP_KEY", APP_KEY)
        .with_migrations(migrations())
        .with_config(move |config, _| {
            config
                .filesystems
                .add_disk("backups", LocalDisk::new(root.join("disk")));
            config
                .filesystems
                .add_disk("broken", LocalDisk::new(root.join("files/notes.txt")));
            let backup = config.section_mut::<Config>();
            backup.backup.name = "shop".into();
            backup.backup.source.databases = Some(Vec::new());
            backup.backup.source.files.include = vec![root.join("files")];
            backup.backup.temporary_directory = root.join("temporary");
            backup.backup.destination.disks = vec!["backups".into()];
            backup.monitor_backups[0].name = "shop".into();
            backup.monitor_backups[0].disks = vec!["backups".into(), "broken".into()];
            backup.notifications.notifications.clear();
        })
        .with_middleware(|middleware, _| {
            middleware.append(first_chunk_of_a_download);
        });
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
}

// A download answers with its first chunk alone, which a stream sends before it reads the rest.
#[middleware]
async fn first_chunk_of_a_download(request: Request, next: Next) -> laravel::Result<Response> {
    let response = next.run(request).await;
    let is_download = response
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .is_some_and(|value| value.as_bytes().starts_with(b"attachment"));
    if !is_download {
        return Ok(response);
    }
    let (parts, body) = response.into_http().into_parts();
    let first = Body::from_stream(body.into_data_stream().take(1));
    Ok(Response::from_http(laravel::axum::http::Response::from_parts(
        parts, first,
    )))
}

/// A member of the shop's staff: the first makes the backups, deletes and downloads the archives, the second sees
/// them, and the others don't.
#[derive(Clone, Debug, Serialize)]
struct Member {
    id: i64,
    name: String,
}

/// A member of the staff kept in a table, who presses "Back up now" in the tests of its run, which the queue reads
/// again by key.
#[model(table = "members")]
struct Staffer {
    id: i64,
    name: String,
}

impl Authenticatable for Staffer {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl BackupUser for Staffer {
    fn can_view_backups(&self) -> bool {
        true
    }

    fn can_manage_backups(&self) -> bool {
        true
    }

    fn can_download_backups(&self) -> bool {
        true
    }
}

/// The staff's notifications, which tell who pressed "Back up now" how it went.
#[model(table = "notifications")]
#[derive(halogen::DatabaseNotificationStore)]
#[database_notification(user = Staffer)]
struct DatabaseNotification {
    id: Ulid,
    user_id: i64,
    data: Json<halogen::schema::Notification>,
    read_at: Option<Timestamp>,
    created_at: Timestamp,
}

impl Member {
    fn new(id: i64, name: &str) -> Self {
        Self {
            id,
            name: name.to_owned(),
        }
    }
}

impl Authenticatable for Member {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl BackupUser for Member {
    fn can_view_backups(&self) -> bool {
        self.id <= 2
    }

    fn can_manage_backups(&self) -> bool {
        self.id == 1
    }

    fn can_download_backups(&self) -> bool {
        self.id == 1
    }
}

/// Who makes the backups, deletes and downloads the archives.
fn ada() -> Member {
    Member::new(1, "Ada")
}

/// Who sees them alone.
fn bao() -> Member {
    Member::new(2, "Bao")
}

/// Who is let into the panel, and not to its backups.
fn eve() -> Member {
    Member::new(3, "Eve")
}

const APP_KEY: &str = "base64:aGFsb2dlbi1iYWNrdXAtdGVzdC1rZXktMzItYnl0ZXM=";

/// The ID of the archive `name` of the disk `backups`.
fn key(name: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(APP_KEY.as_bytes()).unwrap();
    mac.update(format!("backups:shop/{name}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

async fn assert_last_run(app: &Application, description: &str) {
    let page = app
        .get("/admin/backups")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen();
    let run = page.widget_data::<LastRun<Member>>().await;
    assert_eq!(run.stats.len(), 1, "one card of the last run");
    assert_eq!(run.stats[0].value, "Failed");
    assert_eq!(run.stats[0].description.as_deref(), Some(description));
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
    assert_plugin_conforms::<Member, React>(Backup::default());
    assert_plugin_conforms::<Member, React>(Backup::default().navigation_group("Administration"));
    assert_plugin_conforms::<Member, React>(Backup::default().cluster::<Support>());
    assert_plugin_conforms::<CheckUser, React>(Backup::default());
}

/// The abilities that a role grants, by the names that the Go module's test expects too.
#[laravel::test(app = create)]
async fn the_panel_lists_the_plugins_abilities_by_name(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel<Member>>().await?;
    let listed: Vec<_> = panel
        .abilities()
        .iter()
        .map(|ability| {
            assert_eq!(ability.subject(), &AbilitySubject::Resource("backups".into()));
            assert_eq!(ability.label(), "archives");
            (ability.ability().name(), ability.ability().takes_record())
        })
        .collect();
    let expected = [
        ("BackupPolicy::view_any", false),
        ("BackupPolicy::create", false),
        ("BackupPolicy::view", true),
        ("BackupPolicy::update", true),
        ("BackupPolicy::delete", true),
        ("DownloadArchive::authorize", true),
        ("BackUpNow::authorize", false),
    ]
    .map(|(name, takes_record)| (name.to_owned(), takes_record));
    assert_eq!(listed, expected);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_list_has_the_archives_newest_first_and_each_card_says_what_is_wrong(app: Application) {
    let page = app
        .get("/admin/backups")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen();
    page.equals("records.data.0.name", NEW)
        .equals("records.data.1.name", OLD);
    let cards = page.widget_data::<DestinationCards<Member>>().await;
    assert_eq!(cards.stats[0].label, "shop on the backups disk");
    assert_eq!(cards.stats[0].value, "Unhealthy");
    let too_old = cards.stats[0].description.as_deref().unwrap_or_default();
    assert!(too_old.contains("older than the monitor allows"), "{too_old}");
    assert!(too_old.contains(":size in total"), "{too_old}");
    let size = &cards.stats[0].description_values["size"].value;
    assert_eq!(*size, serde_json::json!(1024 + (1_u64 << 40)));
    assert_eq!(cards.stats[1].value, "Unreachable");
    assert_eq!(
        cards.stats[1].description.as_deref(),
        Some("The disk can't be read. The log has the details.")
    );
}

/// A check of the application's own, which the card counts and whose message it leaves to the log.
#[laravel::test(app = create_with_a_check_of_its_own)]
async fn a_card_counts_the_applications_own_checks_that_fail(app: Application) -> laravel::Result<()> {
    let page = app
        .get("/admin/backups")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen();
    let cards = page.widget_data::<DestinationCards<Member>>().await;
    assert_eq!(
        cards.stats[0].description.as_deref(),
        Some(
            "The newest archive is older than the monitor allows. The archives take more room than the monitor allows. \
             The destination fails one of the application's own checks. The log has the details. Last backup \
             :newest, :size in total."
        )
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_user_who_cant_see_the_backups_gets_none_of_them(app: Application) {
    app.get("/admin/backups").acting_as(&eve()).await.assert_forbidden();
    let panel = app.halogen::<Member>();
    panel
        .call_resource_action::<Backups, BackUpNow>(())
        .acting_as(&eve())
        .await
        .assert_forbidden();
    panel
        .call_action::<Backups, DownloadArchive<Member>>(key(NEW), ())
        .acting_as(&eve())
        .with_password_confirmed(&eve())
        .await
        .assert_forbidden();
}

#[laravel::test(app = create)]
async fn a_download_streams_the_archive_behind_its_ability_and_the_password(app: Application) {
    let panel = app.halogen::<Member>();
    panel
        .call_action::<Backups, DownloadArchive<Member>>(key(NEW), ())
        .acting_as(&bao())
        .await
        .assert_forbidden();
    panel
        .call_action::<Backups, DownloadArchive<Member>>(key(NEW), ())
        .acting_as(&ada())
        .await
        .assert_status(423);
    let started = panel
        .call_action::<Backups, DownloadArchive<Member>>(key(NEW), ())
        .acting_as(&ada())
        .with_password_confirmed(&ada())
        .header("x-inertia", "true")
        .await;
    started.assert_status(409);
    let link = started.header("x-inertia-location").expect("the link").to_owned();
    app.get(link.as_str()).acting_as(&bao()).await.assert_not_found();
    let download = app.get(link.as_str()).acting_as(&ada()).with_password_confirmed(&ada());
    let file = tokio::time::timeout(Duration::from_secs(60), download)
        .await
        .expect("the archive's first bytes, before it is read whole");
    file.assert_ok().assert_download(NEW);
    assert!((1..=1 << 24).contains(&file.bytes().len()), "{}", file.bytes().len());
    panel
        .call_action::<Backups, DownloadArchive<Member>>("6574632f706173737764", ())
        .acting_as(&ada())
        .with_password_confirmed(&ada())
        .await
        .assert_not_found();
}

#[laravel::test(app = create)]
async fn the_newest_archive_of_a_destination_stays(app: Application) -> laravel::Result<()> {
    let panel = app.halogen::<Member>();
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
    let store = halogen_backup::Archives;
    assert!(!RecordStore::<Member>::exists(&store, &key(OLD)).await?);
    assert!(RecordStore::<Member>::exists(&store, &key(NEW)).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn an_archive_that_became_the_newest_since_the_list_was_read_stays(app: Application) -> laravel::Result<()> {
    app.get("/admin/backups").acting_as(&ada()).await.assert_ok();
    let disk = laravel::storage::disk("backups")?;
    disk.delete(&format!("shop/{NEW}")).await?;
    app.halogen::<Member>()
        .call_action::<Backups, DeleteAction>(key(OLD), ())
        .acting_as(&ada())
        .from("/admin/backups")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "It is the newest archive of its destination.");
    assert!(disk.exists(&format!("shop/{OLD}")).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn back_up_now_is_for_who_makes_the_backups(app: Application) {
    app.halogen::<Member>()
        .call_resource_action::<Backups, BackUpNow>(())
        .acting_as(&bao())
        .await
        .assert_forbidden();
}

/// "Back up now" runs on the `backups` queue, one run at a time, and its notification tells the member how it went.
#[laravel::test(app = create_for_runs)]
async fn back_up_now_makes_a_backup_on_its_queue_one_at_a_time(app: Application) -> laravel::Result<()> {
    let ada = create!(Staffer { id: 1, name: "Ada" }).await?;
    let queue = queue::fake();
    let notifications = notification::fake();
    let back_up = || {
        app.halogen::<Staffer>()
            .call_resource_action::<StaffBackups, BackUpNow>(())
            .acting_as(&ada)
            .from("/admin/backups")
            .follow_redirects()
    };
    back_up()
        .await
        .assert_halogen()
        .assert_not_notified()
        .equals("queuedRuns.0.label", "Back up now")
        .missing("queuedRuns.0.notification");
    back_up()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Back up now is running already");
    assert_eq!(queue.batches().len(), 1, "the refused press queues nothing");
    assert_eq!(queue.batches()[0].queue(), Some("backups"));

    let (jobs, finished) = queue.queued_run::<StaffBackups, DatabaseNotification, Staffer>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    notifications.assert_database_notification_sent::<Notification>(&ada, |notification| {
        notification.title == "The backup finished." && notification.status == Status::Success
    });
    app.get("/admin/backups")
        .acting_as(&ada)
        .await
        .assert_halogen()
        .equals("records.total", 3);
    Ok(())
}

#[laravel::test(app = create_for_runs)]
async fn a_member_starts_five_backups_an_hour_at_most(app: Application) -> laravel::Result<()> {
    let ada = create!(Staffer { id: 1, name: "Ada" }).await?;
    let queue = queue::fake();
    let _notifications = notification::fake();
    let back_up = || {
        app.halogen::<Staffer>()
            .call_resource_action::<StaffBackups, BackUpNow>(())
            .acting_as(&ada)
            .from("/admin/backups")
    };
    for _ in 0..5 {
        back_up().await.assert_redirect();
        let (_, finished) = queue.queued_run::<StaffBackups, DatabaseNotification, Staffer>();
        app.callback(finished).finally().await?;
        app.job(queue.queued_run_finish::<DatabaseNotification>())
            .await
            .assert_succeeded();
    }
    back_up().await.assert_status(429);
    Ok(())
}

#[laravel::test(app = create_for_runs)]
async fn a_backup_that_finds_another_running_makes_none(app: Application) -> laravel::Result<()> {
    let ada = create!(Staffer { id: 1, name: "Ada" }).await?;
    let queue = queue::fake();
    let notifications = notification::fake();
    app.halogen::<Staffer>()
        .call_resource_action::<StaffBackups, BackUpNow>(())
        .acting_as(&ada)
        .await;
    let (jobs, finished) = queue.queued_run::<StaffBackups, DatabaseNotification, Staffer>();
    // The lock that `--isolated` takes.
    let held = cache::lock("spatie-backup", 1.hour())?;
    held.get(|| async {
        for job in jobs {
            app.job(job).await.assert_succeeded();
        }
        Ok::<_, laravel::Error>(())
    })
    .await?
    .expect("the lock");
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    notifications.assert_database_notification_sent::<Notification>(&ada, |notification| {
        notification.title == "No backup was made: another one was running." && notification.status == Status::Warning
    });
    Ok(())
}

#[laravel::test(app = create_for_runs_of_a_second)]
async fn a_backup_stops_at_the_plugins_timeout(app: Application) -> laravel::Result<()> {
    let ada = create!(Staffer { id: 1, name: "Ada" }).await?;
    let queue = queue::fake();
    let notifications = notification::fake();
    app.halogen::<Staffer>()
        .call_resource_action::<StaffBackups, BackUpNow>(())
        .acting_as(&ada)
        .await;
    let (jobs, finished) = queue.queued_run::<StaffBackups, DatabaseNotification, Staffer>();
    let manager = laravel::resolve::<Mutex<BackupManager>>().await?;
    let held = manager.lock().await;
    for job in jobs {
        app.job(job).await.assert_failed();
    }
    drop(held);
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    notifications.assert_database_notification_sent::<Notification>(&ada, |notification| {
        notification.title == "Back up now didn't finish"
    });
    Ok(())
}

#[laravel::test(app = create)]
async fn a_scheduled_run_that_fails_shows_when_and_leaves_why_to_the_log(app: Application) -> laravel::Result<()> {
    event::dispatch(BackupHasFailed {
        disk_name: None,
        backup_name: Some("shop".into()),
        error: "pg_dump isn't installed".into(),
    })
    .await?;
    assert_last_run(&app, "It failed :failed. The log has the error.").await;
    Ok(())
}

/// "Back up now" that fails tells the member so in the plugin's words, and the destination's card says when.
#[laravel::test(app = create_for_runs_that_fail)]
async fn back_up_now_that_fails_says_so_and_leaves_the_error_to_the_log(app: Application) -> laravel::Result<()> {
    let ada = create!(Staffer { id: 1, name: "Ada" }).await?;
    let queue = queue::fake();
    let notifications = notification::fake();
    app.halogen::<Staffer>()
        .call_resource_action::<StaffBackups, BackUpNow>(())
        .acting_as(&ada)
        .await;
    let (jobs, finished) = queue.queued_run::<StaffBackups, DatabaseNotification, Staffer>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    notifications.assert_database_notification_sent::<Notification>(&ada, |notification| {
        notification.title == "The backup failed."
            && notification.body.as_deref() == Some("The log has the error.")
            && notification.status == Status::Danger
    });
    let page = app
        .get("/admin/backups")
        .acting_as(&ada)
        .await
        .assert_ok()
        .assert_halogen();
    let cards = page.widget_data::<DestinationCards<Staffer>>().await;
    assert_eq!(
        cards.stats[1].description.as_deref(),
        Some("The disk can't be read. The last run failed :failed. The log has the details.")
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn the_sidebar_counts_the_destinations_that_backup_monitor_found_unhealthy(app: Application) {
    app.command("backup:monitor").await;
    app.get("/admin/backups")
        .acting_as(&bao())
        .await
        .assert_halogen()
        .reload_only(&["navigationBadges"])
        .await
        .equals("navigationBadges./admin/backups.label", "2");
}

/// The settings of the other package.
#[derive(Clone, Debug, PartialEq)]
struct OtherConfig(&'static str);

/// Another plugin whose service provider is a package of Spatie's tools, as laravel-backup's is.
#[derive(Default)]
struct OtherPackage;

impl Plugin<Member> for OtherPackage {
    const ID: &'static str = "other";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(Package::<Self>::new("other").config_defaults(OtherConfig("other")));
    }

    fn register(&self, panel: Panel<Member>, _config: &()) -> Panel<Member> {
        panel
    }
}

/// The application whose panel adds the other plugin first, since Laravel keeps the first provider of a type.
fn create_beside_another_package() -> Application {
    application(panel().plugin::<OtherPackage>().plugin::<Backup>())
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

#[laravel::test(app = create)]
async fn the_plugin_brings_its_vietnamese(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        lang::set_locale("vi");
        assert_eq!(lang::get!("Backups"), "Sao lưu");
        Ok(())
    })
    .await
}
