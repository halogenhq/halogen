//! The Operations plugin, the crate `halogen-operations`: the editors and the admins see the queue, the
//! failed and the finished jobs, the batches, the workflows' runs, the schedule's tasks and their own in the
//! Operations cluster, and the rest of the staff see none of it. The editors rebuild a title's search index
//! there. The crate's own tests cover the cards, the lists and the actions.

use app::admin::navigation::OperationsCluster;
use app::admin::operations::{RebuildSearchIndex, operations};
use app::admin::resources::PostResource;
use app::models::{DatabaseNotification, Post, Role, User};
use halogen::testing::prelude::*;
use halogen::testing::{ActivityEvent, assert_plugin_conforms};
use halogen::{Notification, Status};
use halogen_operations::{FinishedJob, RunOutcome, TaskResource};
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{notification, queue};

use crate::support::{Masthead, anvil, draft, forge, staff};

const PAGES: [&str; 7] = [
    "queues",
    "failed-jobs",
    "finished-jobs",
    "batches",
    "workflow-runs",
    "schedule",
    "operations-tasks",
];

#[test]
fn the_operations_plugin_conforms() {
    assert_plugin_conforms::<User, React>(operations());
}

#[laravel::test]
async fn the_editors_and_the_admins_see_the_queued_work_and_the_viewers_dont(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    for page in PAGES {
        let url = format!("/admin/forge/operations/{page}");
        for member in [&masthead.admin, &masthead.editor] {
            app.get(&url)
                .acting_as_past_challenge(member)
                .await
                .assert_ok()
                .assert_halogen();
        }
        for member in [&masthead.author, &masthead.viewer] {
            app.get(&url).acting_as_past_challenge(member).await.assert_forbidden();
        }
    }
    Ok(())
}

/// Rebuilding the search index is a task on the search queue, as one job that puts every post of the title back, and
/// none of its sister title's, then tells the editor how many it holds. A second rebuild meanwhile is refused, and the
/// Tasks page says who started the last one, of the open title alone.
#[laravel::test]
async fn the_search_index_is_rebuilt_on_the_queue_for_the_titles_posts(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = staff(Role::Editor).await?;
    let posts = [draft(&editor, "One").await?, draft(&editor, "Two").await?];
    let elsewhere = create!(Post::factory() { title: "Elsewhere" }).recycle(&anvil).await?;
    let queue = queue::fake();
    let notifications = notification::fake();
    let rebuild = || {
        app.halogen()
            .tenant(&forge)
            .in_cluster::<OperationsCluster>()
            .call_action::<TaskResource<User>, RebuildSearchIndex>("rebuild-search-index", ())
            .acting_as_past_challenge(&editor)
            .from("/admin/forge/operations/operations-tasks")
            .follow_redirects()
    };

    rebuild()
        .await
        .assert_halogen()
        .assert_not_notified()
        .equals("queuedRuns.0.label", "Rebuild the search index");
    rebuild()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Rebuild the search index is running already");
    assert_eq!(queue.batches().len(), 1, "the refused rebuild queues nothing");
    assert_eq!(queue.batches()[0].queue(), Some("search"));

    let (jobs, finished) = queue.queued_run::<TaskResource<User>, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    let panel = app.halogen().tenant(&forge);
    for post in &posts {
        panel
            .assert_activity_logged::<PostResource>(&post.id, |entry| {
                entry.event == ActivityEvent::Action("reindexed".into())
            })
            .await;
    }
    panel.assert_activity_not_logged::<PostResource>(&elsewhere.id).await;
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        notification.title == "The search index holds the title's 2 posts" && notification.status == Status::Success
    });

    app.halogen()
        .tenant(&forge)
        .in_cluster::<OperationsCluster>()
        .index::<TaskResource<User>>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("records.data.0.outcome", "succeeded")
        .equals("records.data.0.started_by", format!("{} (Editor)", editor.name));
    let sister = User::factory()
        .has(User::publications, &anvil)
        .editor()
        .create()
        .await?;
    app.halogen()
        .tenant(&anvil)
        .in_cluster::<OperationsCluster>()
        .index::<TaskResource<User>>()
        .acting_as_past_challenge(&sister)
        .await
        .assert_halogen()
        .equals("records.data.0.outcome", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn a_task_reads_in_the_language_of_the_editor_who_starts_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let minh = create!(User::factory().has(User::publications, &forge).editor() { locale: "vi" }).await?;
    draft(&minh, "One").await?;
    let (queue, notifications) = (queue::fake(), notification::fake());
    app.halogen()
        .tenant(&forge)
        .in_cluster::<OperationsCluster>()
        .call_action::<TaskResource<User>, RebuildSearchIndex>("rebuild-search-index", ())
        .acting_as_past_challenge(&minh)
        .await;
    let (jobs, finished) = queue.queued_run::<TaskResource<User>, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    notifications.assert_database_notification_sent::<Notification>(&minh, |notification| {
        notification.title == "Chỉ mục tìm kiếm có 1 bài viết của ấn phẩm"
    });
    let run = FinishedJob::query().first().await?.expect("the run");
    assert_eq!(run.outcome, RunOutcome::Succeeded);
    Ok(())
}
