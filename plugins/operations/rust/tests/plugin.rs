//! The Operations plugin conforms to the panel's plugin contract, and in an application of its own it shows the
//! queues, the failed jobs, the batches and the workflows' runs, changes them for a user who may, never shows a job's
//! payload, and registers the schedule monitor beside another Spatie package. The tests run on SQLite, or on the
//! database that `DATABASE_URL` names.

use halogen::action::{DeleteAction, DeleteBulkAction};
use halogen::store::RecordStore;
use halogen::testing::prelude::*;
use halogen::testing::{assert_plugin_conforms, plugin_app};
use halogen::{AbilitySubject, Cluster, Panel, Plugin, Status, any_user};
use halogen_operations::spatie_schedule_monitor::{Config, MonitoredTask, ScheduleMonitor};
use halogen_operations::{
    BatchResource, Batches, CancelBatch, CancelRun, CheckUser, FailedJobResource, FailedJobs, Operations,
    OperationsUser, QueueSizesWidget, RetryJob, RetryJobs, RetryRun, WorkflowRunResource, WorkflowRuns,
};
use halogen_react::React;
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::{self, values};
use laravel::foundation::{ApplicationBuilder, Providers};
use laravel::hash::PasswordHash;
use laravel::lang;
use laravel::queue::{Queueable, job};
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

/// A reminder that waits on the queue for a worker.
#[derive(Debug, Clone, Queueable)]
struct SendReminder;

#[job(name = "tests.send-reminder")]
impl SendReminder {
    async fn handle(self) -> laravel::Result<()> {
        Ok(())
    }
}

fn monitor() -> ScheduleMonitor {
    ScheduleMonitor::new([MonitoredTask::new("newsletter", "0 7 * * *").expect("a task")]).expect("a monitor")
}

fn panel() -> Panel<Member> {
    Panel::new(any_user::<Member>).renderer::<React>().plugin_with(
        Operations::default()
            .queues([("database", "mail"), ("redis", "mail")])
            .schedule_monitor(monitor()),
    )
}

// Its jobs run as they're dispatched, as the workflows' steps do.
fn create() -> Application {
    configure(panel()).create()
}

/// The application whose jobs wait on the database queue for a worker.
fn create_on_the_database_queue() -> Application {
    configure(panel()).with_env("QUEUE_CONNECTION", "database").create()
}

fn application(panel: Panel<Member>) -> Application {
    configure(panel).create()
}

fn configure(panel: Panel<Member>) -> ApplicationBuilder {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel)
        .with_migrations(migrations())
        // Nothing answers here, whatever Redis the machine runs.
        .with_env("REDIS_URL", "redis://127.0.0.1:1");
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
}

/// A member of the staff: the first manages the queued work, the second sees it, and the others don't.
#[derive(Clone, Debug, Serialize)]
struct Member {
    id: i64,
    name: String,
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

impl OperationsUser for Member {
    fn can_view_operations(&self) -> bool {
        self.id <= 2
    }

    fn can_manage_operations(&self) -> bool {
        self.id == 1
    }
}

/// Who manages the queued work.
fn ada() -> Member {
    Member::new(1, "Ada")
}

/// Who sees it alone.
fn bao() -> Member {
    Member::new(2, "Bao")
}

/// Who is let into the panel, and not to its queued work.
fn eve() -> Member {
    Member::new(3, "Eve")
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
    assert_plugin_conforms::<Member, React>(Operations::default());
    assert_plugin_conforms::<Member, React>(
        Operations::default()
            .navigation_group("Administration")
            .queues([("redis", "mail")])
            .schedule_monitor(monitor()),
    );
    assert_plugin_conforms::<Member, React>(Operations::default().cluster::<Support>());
    assert_plugin_conforms::<CheckUser, React>(Operations::default());
}

/// The abilities that a roles plugin grants, with the Go module's names and answers. Go lists its retry of a batch
/// beside them.
#[laravel::test(app = create)]
async fn the_panel_lists_the_plugins_abilities_under_the_names_of_both_languages(
    _app: Application,
) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel<Member>>().await?;
    let mut listed = Vec::new();
    for ability in panel.abilities() {
        let (AbilitySubject::Resource(slug) | AbilitySubject::Page(slug)) = ability.subject() else {
            panic!("the panel lists {ability:?} of its own");
        };
        let answer = match panel.allows(&bao(), &ability).await? {
            Some(true) => "allowed",
            Some(false) => "denied",
            None => "depends on the record",
        };
        listed.push(format!("{slug} · {}: {answer}", ability.ability().name()));
    }
    listed.sort();
    assert_eq!(
        listed,
        [
            "batches · CancelBatch::authorize: depends on the record",
            "batches · OperationsPolicy::create: denied",
            "batches · OperationsPolicy::delete: depends on the record",
            "batches · OperationsPolicy::update: depends on the record",
            "batches · OperationsPolicy::view: depends on the record",
            "batches · OperationsPolicy::view_any: allowed",
            "failed-jobs · OperationsPolicy::create: denied",
            "failed-jobs · OperationsPolicy::delete: depends on the record",
            "failed-jobs · OperationsPolicy::update: depends on the record",
            "failed-jobs · OperationsPolicy::view: depends on the record",
            "failed-jobs · OperationsPolicy::view_any: allowed",
            "failed-jobs · RetryJob::authorize: depends on the record",
            "failed-jobs · RetryJobs::authorize: depends on the record",
            "queues · OperationsPolicy::view_any: allowed",
            "schedule · OperationsPolicy::view_any: allowed",
            "workflow-runs · CancelRun::authorize: depends on the record",
            "workflow-runs · OperationsPolicy::create: denied",
            "workflow-runs · OperationsPolicy::delete: depends on the record",
            "workflow-runs · OperationsPolicy::update: depends on the record",
            "workflow-runs · OperationsPolicy::view: depends on the record",
            "workflow-runs · OperationsPolicy::view_any: allowed",
            "workflow-runs · RetryRun::authorize: depends on the record",
        ]
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn the_sidebar_files_the_pages_in_one_group_and_counts_the_failed_jobs(app: Application) -> laravel::Result<()> {
    fail_a_job("job-1", "default", 5).await?;
    let page = app
        .get("/admin/queues")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen();
    page.equals("panel.navigation.0.label", "Operations");
    for (index, label) in ["Queues", "Failed jobs", "Batches", "Workflows", "Schedule"]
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

#[laravel::test(app = create_on_the_database_queue)]
async fn the_queues_page_has_a_card_for_the_default_queue_and_each_named_one(app: Application) -> laravel::Result<()> {
    SendReminder.dispatch().await?;
    let page = app
        .get("/admin/queues")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen();
    let cards = page.widget_data::<QueueSizesWidget<Member>>().await;
    let labels: Vec<_> = cards.stats.iter().map(|stat| stat.label.as_str()).collect();
    assert_eq!(labels, ["default on database", "mail on database", "mail on redis"]);
    assert_eq!(cards.stats[0].value, 1);
    let waiting = cards.stats[0].description.as_deref().unwrap_or_default();
    assert!(waiting.ends_with("The oldest was queued :oldest."), "{waiting}");
    assert!(cards.stats[0].description_values.contains_key("oldest"));
    assert!(!cards.stats[1].description_values.contains_key("oldest"));
    assert_eq!(cards.stats[2].value, "No answer");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_failed_jobs_are_listed_newest_first_without_their_payload(app: Application) -> laravel::Result<()> {
    fail_a_job("job-1", "default", 60).await?;
    fail_a_job("job-2", "mail", 5).await?;
    let list = app
        .halogen()
        .index::<FailedJobResource<Member>>()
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
        .show::<FailedJobResource<Member>>("job-2")
        .acting_as(&bao())
        .await;
    view.assert_ok().assert_dont_see("s3cret");
    view.assert_halogen()
        .equals("record.error", "The mail server refused the message.");
    Ok(())
}

#[laravel::test(app = create)]
async fn only_a_user_who_manages_the_work_forgets_a_failed_job(app: Application) -> laravel::Result<()> {
    fail_a_job("job-1", "default", 5).await?;
    let forget = || {
        app.halogen::<Member>()
            .call_action::<FailedJobResource<Member>, DeleteAction>("job-1", ())
    };
    forget().acting_as(&bao()).await.assert_forbidden();
    assert_eq!(db::table("failed_jobs").count().await?, 1);
    forget().acting_as(&ada()).await.assert_redirect();
    assert_eq!(db::table("failed_jobs").count().await?, 0);
    Ok(())
}

#[laravel::test(app = create)]
async fn only_a_user_who_manages_the_work_forgets_a_selection_of_failed_jobs(app: Application) -> laravel::Result<()> {
    for id in ["job-1", "job-2", "job-3"] {
        fail_a_job(id, "default", 5).await?;
    }
    let forget = || {
        app.halogen::<Member>()
            .call_bulk_action::<FailedJobResource<Member>, DeleteBulkAction>(["job-1", "job-2"], ())
    };
    // A bulk run skips each record that its user may not change, and forgets none of them.
    forget().acting_as(&bao()).await.assert_redirect();
    assert_eq!(db::table("failed_jobs").count().await?, 3);
    forget().acting_as(&ada()).await.assert_redirect();
    assert_eq!(db::table("failed_jobs").count().await?, 1);
    Ok(())
}

/// A reminder that used up its tries on `connection`, as a worker leaves it.
async fn fail_a_reminder(connection: &str) -> laravel::Result<String> {
    let id = SendReminder.dispatch().await?.expect("the job is queued").to_string();
    let payload: String = db::table("jobs").value("payload").await?.expect("a payload");
    db::table("jobs").delete().await?;
    db::table("failed_jobs")
        .insert(values! {
            job_id: id.as_str(),
            connection: connection,
            queue: "default",
            payload: payload,
            error: "The mail server refused the message.",
            failed_at: laravel::now().timestamp(),
        })
        .await?;
    Ok(id)
}

#[laravel::test(app = create_on_the_database_queue)]
async fn only_a_user_who_manages_the_work_queues_a_failed_job_again(app: Application) -> laravel::Result<()> {
    let id = fail_a_reminder("database").await?;
    let retry = || {
        app.halogen::<Member>()
            .call_action::<FailedJobResource<Member>, RetryJob<Member>>(&id, ())
            .from("/admin/failed-jobs")
            .follow_redirects()
    };
    retry().acting_as(&bao()).await.assert_forbidden();
    assert_eq!(db::table("jobs").count().await?, 0);
    retry()
        .acting_as(&ada())
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The job is queued again.");
    assert_eq!(db::table("jobs").count().await?, 1);
    assert_eq!(db::table("failed_jobs").count().await?, 0);
    Ok(())
}

#[laravel::test(app = create_on_the_database_queue)]
async fn a_job_that_cant_be_queued_again_stays(app: Application) -> laravel::Result<()> {
    let id = fail_a_reminder("gone").await?;
    app.halogen::<Member>()
        .call_action::<FailedJobResource<Member>, RetryJob<Member>>(&id, ())
        .acting_as(&ada())
        .from("/admin/failed-jobs")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Danger,
            "The job wasn't queued again. Another dispatch may hold its unique lock, and the log has the error.",
        );
    assert_eq!(db::table("failed_jobs").count().await?, 1);
    Ok(())
}

#[laravel::test(app = create_on_the_database_queue)]
async fn a_selection_of_failed_jobs_is_queued_again_but_for_the_one_that_cant_be(
    app: Application,
) -> laravel::Result<()> {
    let mut ids = Vec::new();
    for connection in ["database", "gone", "database"] {
        ids.push(fail_a_reminder(connection).await?);
    }
    let retry = || {
        app.halogen::<Member>()
            .call_bulk_action::<FailedJobResource<Member>, RetryJobs<Member>>(&ids, ())
    };
    retry().acting_as(&bao()).await.assert_redirect();
    assert_eq!(db::table("failed_jobs").count().await?, 3);
    retry().acting_as(&ada()).await.assert_redirect();
    assert_eq!(db::table("jobs").count().await?, 2);
    assert_eq!(
        db::table("failed_jobs").pluck::<String>("job_id").await?,
        [ids[1].as_str()]
    );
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
        .index::<BatchResource<Member>>()
        .acting_as(&bao())
        .await
        .assert_halogen()
        .equals("records.data.0.name", "Import of subscribers")
        .equals("records.data.0.state", "failing")
        .equals("records.data.0.progress", 25);
    let cancel = || {
        app.halogen::<Member>()
            .call_action::<BatchResource<Member>, CancelBatch<Member>>(id, ())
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
        .show::<WorkflowRunResource<Member>>(run)
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.status", "failed")
        .equals("record.steps.0.values.name", "charge the card");
    app.halogen::<Member>()
        .call_action::<WorkflowRunResource<Member>, RetryRun<Member>>(run, ())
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
        app.halogen::<Member>()
            .call_action::<WorkflowRunResource<Member>, CancelRun<Member>>(run, ())
            .acting_as(&ada())
            .from("/admin/workflow-runs")
    };
    cancel(import).await;
    assert_eq!(status(import).await?, Some(laravel::workflow::Status::Waiting));
    cancel(run)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The run is cancelled.");
    assert_eq!(status(run).await?, Some(laravel::workflow::Status::Cancelled));
    Ok(())
}

#[laravel::test(app = create)]
async fn a_user_who_cant_see_the_work_gets_none_of_it(app: Application) -> laravel::Result<()> {
    for page in ["queues", "failed-jobs", "batches", "workflow-runs", "schedule"] {
        app.get(format!("/admin/{page}"))
            .acting_as(&eve())
            .await
            .assert_forbidden();
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn only_a_user_who_manages_the_work_retries_or_cancels_a_run(app: Application) -> laravel::Result<()> {
    let failed: RunId = Charge {
        payment: 1,
        declined: true,
    }
    .start()
    .await?;
    let waiting: RunId = Charge {
        payment: 2,
        declined: false,
    }
    .start()
    .await?;
    let panel = app.halogen::<Member>();
    panel
        .call_action::<WorkflowRunResource<Member>, RetryRun<Member>>(failed, ())
        .acting_as(&bao())
        .await
        .assert_forbidden();
    panel
        .call_action::<WorkflowRunResource<Member>, CancelRun<Member>>(waiting, ())
        .acting_as(&bao())
        .await
        .assert_forbidden();
    assert_eq!(status(failed).await?, Some(laravel::workflow::Status::Failed));
    assert_eq!(status(waiting).await?, Some(laravel::workflow::Status::Waiting));
    Ok(())
}

#[laravel::test(app = create)]
async fn a_failed_import_is_resumed_by_its_owner_and_not_retried_here(app: Application) -> laravel::Result<()> {
    let import: RunId = Charge {
        payment: 1,
        declined: true,
    }
    .start()
    .attribute("import", "subscribers")
    .attribute("rows", "12")
    .attribute("list", "subscribers:1")
    .await?;
    app.halogen()
        .show::<WorkflowRunResource<Member>>(import)
        .acting_as(&bao())
        .await
        .assert_halogen()
        .equals(
            "record.resumed_by",
            "From the panel's notifications, which check that the import's file is still kept.",
        );
    app.halogen::<Member>()
        .call_action::<WorkflowRunResource<Member>, RetryRun<Member>>(import, ())
        .acting_as(&ada())
        .await
        .assert_forbidden();
    assert_eq!(status(import).await?, Some(laravel::workflow::Status::Failed));
    Ok(())
}

async fn status(run: RunId) -> laravel::Result<Option<laravel::workflow::Status>> {
    Ok(laravel::workflow::find(run).await?.map(|run| run.status()))
}

#[laravel::test(app = create)]
async fn a_full_last_page_of_runs_offers_no_next_one(app: Application) -> laravel::Result<()> {
    for payment in 0..25 {
        Charge {
            payment,
            declined: false,
        }
        .start()
        .await?;
    }
    app.get("/admin/workflow-runs")
        .acting_as(&bao())
        .await
        .assert_halogen()
        .equals("records.to", 25)
        .equals("records.next_page_url", json!(null));
    Ok(())
}

#[laravel::test(app = create)]
async fn whatever_is_gone_is_told_from_what_is_out_of_reach(app: Application) -> laravel::Result<()> {
    fail_a_job("job-1", "default", 5).await?;
    let run: RunId = Charge {
        payment: 1,
        declined: false,
    }
    .start()
    .await?;
    let (jobs, batches, runs) = (FailedJobs, Batches, WorkflowRuns);
    assert!(RecordStore::<Member>::exists(&jobs, "job-1").await?);
    app.halogen::<Member>()
        .call_action::<FailedJobResource<Member>, DeleteAction>("job-1", ())
        .acting_as(&ada())
        .await
        .assert_redirect();
    assert!(!RecordStore::<Member>::exists(&jobs, "job-1").await?);
    assert!(!RecordStore::<Member>::exists(&batches, "0199f3c2-5b8d-7f3e-9a16-2d4b8e0c7f53").await?);
    assert!(RecordStore::<Member>::exists(&runs, &run.to_string()).await?);
    assert!(!RecordStore::<Member>::exists(&runs, "not-a-run").await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_schedule_says_which_task_is_not_synced(app: Application) -> laravel::Result<()> {
    let monitor = app.resolve::<ScheduleMonitor>().await;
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
    app.get("/admin/schedule")
        .acting_as(&bao())
        .await
        .assert_halogen()
        .reload_only(&["navigationBadges"])
        .await
        .equals("navigationBadges./admin/schedule.label", "1")
        .equals("navigationBadges./admin/schedule.color", "warning");
    monitor.sync(false).await?;
    health("healthy").await;
    Ok(())
}

/// The application whose monitor follows a task more than `monitor()`, which a test syncs alone.
fn create_with_a_second_task() -> Application {
    let tasks = [("digest", "0 8 * * *"), ("newsletter", "0 7 * * *")];
    let monitor = ScheduleMonitor::new(tasks.map(|(name, runs)| MonitoredTask::new(name, runs).expect("a task")));
    application(
        Panel::new(any_user::<Member>)
            .renderer::<React>()
            .plugin_with(Operations::default().schedule_monitor(monitor.expect("a monitor"))),
    )
}

#[laravel::test(app = create_with_a_second_task)]
async fn a_task_that_is_not_synced_leaves_the_health_of_the_others(app: Application) -> laravel::Result<()> {
    monitor().sync(false).await?;
    app.get("/admin/schedule")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("table.records.data.0.name", "digest")
        .equals("table.records.data.0.health", "not_synced")
        .equals("table.records.data.1.name", "newsletter")
        .equals("table.records.data.1.health", "healthy");
    Ok(())
}

/// The settings of the other package.
#[derive(Clone, Debug, PartialEq)]
struct OtherConfig(&'static str);

/// Another plugin whose service provider is a package of Spatie's tools, as the schedule monitor's is.
#[derive(Default)]
struct OtherPackage;

impl Plugin<Member> for OtherPackage {
    const ID: &'static str = "other";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(Package::<OtherConfig>::new("other").config_defaults(OtherConfig("other")));
    }

    fn register(&self, panel: Panel<Member>, _config: &()) -> Panel<Member> {
        panel
    }
}

/// The application whose panel adds the other plugin first: Laravel would keep the first of two providers of one type.
fn create_beside_another_package() -> Application {
    application(
        Panel::new(any_user::<Member>)
            .renderer::<React>()
            .plugin::<OtherPackage>()
            .plugin_with(Operations::default().schedule_monitor(monitor())),
    )
}

#[laravel::test(app = create_beside_another_package)]
async fn the_schedule_monitor_registers_beside_another_spatie_package(app: Application) -> laravel::Result<()> {
    assert_eq!(app.config().get::<OtherConfig>(), Some(&OtherConfig("other")));
    assert!(app.config().get::<Config>().is_some());
    app.command("schedule-monitor:sync")
        .await
        .assert_successful()
        .assert_output_contains("Schedule synchronized.");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_plugin_brings_its_vietnamese(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        lang::set_locale("vi");
        assert_eq!(lang::get!("Operations"), "Vận hành");
        Ok(())
    })
    .await
}
