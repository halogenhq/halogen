//! The Operations plugin conforms to the panel's plugin contract, and in an application of its own it shows the
//! queues, the failed jobs, the batches and the workflows' runs, changes them for a user who may, never shows a job's
//! payload, and registers the schedule monitor beside another Spatie package. The tests run on SQLite, or on the
//! database that `DATABASE_URL` names.

use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use halogen::testing::{FixtureUser, assert_plugin_conforms, plugin_app};
use halogen::{Cluster, Panel, Plugin, Status, any_user};
use halogen_operations::spatie_schedule_monitor::{Config, MonitoredTask, ScheduleMonitor};
use halogen_operations::{
    BatchResource, CancelBatch, CancelRun, FailedJobResource, Operations, OperationsPolicy, OperationsUser,
    QueueSizesWidget, RetryRun, WorkflowRunResource,
};
use halogen_react::React;
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::{self, values};
use laravel::foundation::Providers;
use laravel::hash::PasswordHash;
use laravel::queue::Queueable;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::workflow::{Run, RunId, workflow};
use serde::Serialize;
use serde_json::json;
use spatie_package_tools::Package;

laravel::db::migrations!(fn migrations = "tests/database/migrations");

/// A payment whose provider answers or doesn't.
#[derive(Queueable)]
struct Charge {
    payment: u32,
    declined: bool,
}

#[workflow]
impl Charge {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        let declined = self.declined;
        run.step("charge the card", async move {
            if declined {
                Err(laravel::Error::msg("The card was declined."))
            } else {
                Ok(())
            }
        })
        .tries(1)
        .await?;
        run.wait_for::<()>(format!("the bank's answer to payment {}", self.payment))
            .await?;
        Ok(())
    }
}

fn monitor() -> ScheduleMonitor {
    ScheduleMonitor::new([MonitoredTask::new("newsletter", "0 7 * * *").expect("a task")]).expect("a monitor")
}

fn create() -> Application {
    application(
        Panel::new(any_user::<FixtureUser>).renderer::<React>().plugin_with(
            Operations::default()
                .queues([("database", "mail")])
                .schedule_monitor(monitor()),
        ),
    )
}

fn application(panel: Panel<FixtureUser>) -> Application {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_migrations(migrations());
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

/// Who manages the queued work.
fn ada() -> FixtureUser {
    FixtureUser::new(1, "Ada")
}

/// Who sees it alone.
fn bao() -> FixtureUser {
    FixtureUser::new(2, "Bao")
}

async fn fail_a_job(id: &str, queue: &str, minutes_ago: i64) -> laravel::Result<()> {
    let failed_at = Timestamp::from_second(laravel::now().timestamp().as_second() - minutes_ago * 60)?;
    db::table("failed_jobs")
        .insert(values! {
            job_id: id,
            connection: "database",
            queue: queue,
            payload: r#"{"job":"app::SendReset","display_name":"accounts.send-reset","data":{"token":"s3cret"}}"#,
            error: "The mail server refused the message.",
            failed_at: failed_at,
        })
        .await?;
    Ok(())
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
    assert_plugin_conforms::<FixtureUser, React>(Operations::default());
    assert_plugin_conforms::<FixtureUser, React>(
        Operations::default()
            .navigation_group("Administration")
            .queues([("redis", "mail")])
            .schedule_monitor(monitor()),
    );
    assert_plugin_conforms::<FixtureUser, React>(Operations::default().cluster::<Support>());
}

#[laravel::test(app = create)]
async fn the_sidebar_files_the_pages_in_one_group_and_counts_the_failed_jobs(app: Application) -> laravel::Result<()> {
    app.resolve::<ScheduleMonitor>().await.migrate().await?;
    fail_a_job("job-1", "default", 5).await?;
    let page = app
        .get("/admin/queues")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen();
    page.equals("panel.navigation.0.label", "Operations");
    for (index, label) in ["Queues", "Failed Jobs", "Batches", "Workflows", "Schedule"]
        .iter()
        .enumerate()
    {
        page.equals(&format!("panel.navigation.0.items.{index}.label"), *label);
    }
    page.reload_only(&["navigationBadges"])
        .await
        .equals("navigationBadges./admin/failed-jobs.label", "1");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_queues_page_has_a_card_for_each_queue_that_keeps_jobs(app: Application) {
    let page = app
        .get("/admin/queues")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen();
    let cards = page.widget_data::<QueueSizesWidget<FixtureUser>>().await;
    let labels: Vec<_> = cards.stats.iter().map(|stat| stat.label.as_str()).collect();
    assert!(labels.contains(&"default on database"), "{labels:?}");
    assert!(labels.contains(&"mail on database"), "{labels:?}");
}

#[laravel::test(app = create)]
async fn the_failed_jobs_are_listed_newest_first_without_their_payload(app: Application) -> laravel::Result<()> {
    fail_a_job("job-1", "default", 60).await?;
    fail_a_job("job-2", "mail", 5).await?;
    let list = app
        .halogen()
        .index::<FailedJobResource<FixtureUser>>()
        .acting_as(&bao())
        .await;
    list.assert_dont_see("s3cret");
    list.assert_halogen()
        .equals("records.total", 2)
        .equals("records.data.0.job_id", "job-2")
        .equals("records.data.0.job", "accounts.send-reset")
        .missing("records.data.0.error");
    app.get("/admin/failed-jobs?search=mail%20server")
        .acting_as(&bao())
        .await
        .assert_halogen()
        .equals("records.total", 2);

    let view = app
        .halogen()
        .show::<FailedJobResource<FixtureUser>>("job-2")
        .acting_as(&bao())
        .await;
    view.assert_ok().assert_dont_see("s3cret");
    view.assert_halogen()
        .equals("record.error", "The mail server refused the message.")
        .equals("record.retry", "queue:retry job-2");
    Ok(())
}

#[laravel::test(app = create)]
async fn only_a_user_who_manages_the_work_forgets_a_failed_job(app: Application) -> laravel::Result<()> {
    fail_a_job("job-1", "default", 5).await?;
    let forget = || {
        app.halogen::<FixtureUser>()
            .call_action::<FailedJobResource<FixtureUser>, DeleteAction>("job-1", ())
    };
    forget().acting_as(&bao()).await.assert_forbidden();
    assert_eq!(db::table("failed_jobs").count().await?, 1);
    forget().acting_as(&ada()).await.assert_redirect();
    assert_eq!(db::table("failed_jobs").count().await?, 0);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_batch_shows_its_progress_and_is_cancelled(app: Application) -> laravel::Result<()> {
    let id = "0199f3c2-5b8d-7f3e-9a16-2d4b8e0c7f53";
    db::table("job_batches")
        .insert(values! {
            id: id,
            name: "Import of subscribers",
            total_jobs: 4,
            pending_jobs: 3,
            failed_jobs: 1,
            options: "{}",
            created_at: laravel::now().timestamp(),
        })
        .await?;
    app.halogen()
        .index::<BatchResource<FixtureUser>>()
        .acting_as(&bao())
        .await
        .assert_halogen()
        .equals("records.data.0.name", "Import of subscribers")
        .equals("records.data.0.state", "failing")
        .equals("records.data.0.progress", 25);
    let cancel = || {
        app.halogen::<FixtureUser>()
            .call_action::<BatchResource<FixtureUser>, CancelBatch>(id, ())
    };
    cancel().acting_as(&bao()).await.assert_forbidden();
    cancel()
        .acting_as(&ada())
        .from("/admin/batches")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The batch is cancelled.")
        .equals("records.data.0.state", "cancelled");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_failed_run_shows_its_step_and_is_retried(app: Application) -> laravel::Result<()> {
    let run: RunId = Charge {
        payment: 1,
        declined: true,
    }
    .start()
    .await?;
    app.halogen()
        .show::<WorkflowRunResource<FixtureUser>>(run)
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.status", "failed")
        .equals("record.steps.0.values.name", "charge the card");
    app.halogen::<FixtureUser>()
        .call_action::<WorkflowRunResource<FixtureUser>, RetryRun>(run, ())
        .acting_as(&ada())
        .from("/admin/workflow-runs")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The run goes on.");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_run_that_goes_on_is_cancelled_unless_it_is_a_panels_import(app: Application) -> laravel::Result<()> {
    let run: RunId = Charge {
        payment: 1,
        declined: false,
    }
    .start()
    .await?;
    let import: RunId = Charge {
        payment: 2,
        declined: false,
    }
    .start()
    .attribute("import", "subscribers")
    .attribute("rows", "12")
    .attribute("list", "subscribers:1")
    .await?;
    let cancel = |run: RunId| {
        app.halogen::<FixtureUser>()
            .call_action::<WorkflowRunResource<FixtureUser>, CancelRun>(run, ())
            .acting_as(&ada())
            .from("/admin/workflow-runs")
    };
    cancel(import).await;
    let status = async |run: RunId| -> laravel::Result<_> {
        let found = laravel::workflow::find(run).await?;
        Ok(found.map(|run| run.status()))
    };
    assert_eq!(status(import).await?, Some(laravel::workflow::Status::Waiting));
    cancel(run)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The run is cancelled.");
    assert_eq!(status(run).await?, Some(laravel::workflow::Status::Cancelled));
    Ok(())
}

/// Someone on the staff, whom the application lets into the panel and not to its queued work.
#[derive(Clone, Serialize)]
struct Writer {
    id: i64,
}

impl Authenticatable for Writer {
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

impl OperationsUser for Writer {
    fn can_view_operations(&self) -> bool {
        false
    }

    fn can_manage_operations(&self) -> bool {
        false
    }
}

#[test]
fn a_user_who_cant_see_the_work_sees_and_changes_none_of_it() {
    let writer = Writer { id: 3 };
    assert!(!OperationsPolicy::view_any(&writer).allowed());
    assert!(!OperationsPolicy::view(&writer, &()).allowed());
    assert!(!OperationsPolicy::delete(&writer, &()).allowed());
    assert!(!OperationsPolicy::manage(&writer).allowed());
}

#[laravel::test(app = create)]
async fn the_schedule_says_which_task_is_not_synced(app: Application) -> laravel::Result<()> {
    let monitor = app.resolve::<ScheduleMonitor>().await;
    monitor.migrate().await?;
    let health = async |expected: &str| {
        app.get("/admin/schedule")
            .acting_as(&bao())
            .await
            .assert_ok()
            .assert_halogen()
            .equals("table.records.data.0.name", "newsletter")
            .equals("table.records.data.0.health", json!(expected));
    };
    health("not_synced").await;
    monitor.sync(false).await?;
    health("healthy").await;
    Ok(())
}

/// The settings of the other package.
#[derive(Clone, Debug, PartialEq)]
struct OtherConfig(&'static str);

/// Another plugin whose service provider is a package of Spatie's tools, as the schedule monitor's is.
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
            .plugin_with(Operations::default().schedule_monitor(monitor())),
    )
}

#[laravel::test(app = create_beside_another_package)]
async fn the_schedule_monitor_registers_beside_another_spatie_package(app: Application) -> laravel::Result<()> {
    assert_eq!(app.config().get::<OtherConfig>(), Some(&OtherConfig("other")));
    assert!(app.config().get::<Config>().is_some());
    let monitor = app.resolve::<ScheduleMonitor>().await;
    monitor.migrate().await?;
    app.command("schedule-monitor:sync")
        .await
        .assert_successful()
        .assert_output_contains("Schedule synchronized.");
    Ok(())
}
