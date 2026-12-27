//! The newsletter's scheduler through the newsroom's HTTP API: it sends the week's issue, which runs
//! on the queue, so the call answers `202` at once with the URL of the run, where the scheduler
//! follows the send to its end. Another staff member's token finds no such run.

use app::admin::actions::SendIssue;
use app::admin::resources::IssueResource;
use app::models::{
    DatabaseNotification, HeadingBlock, Issue, IssueSection, IssueStatus, Role, Subscriber, SubscriberStatus,
};
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{notification, queue};
use serde_json::json;

use crate::support::{forge, staff};

#[laravel::test]
async fn the_scheduler_follows_the_send_it_started_at_its_run_url(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    create!(Subscriber::factory() { email: "ada@example.com", status: SubscriberStatus::Subscribed })
        .recycle(&forge)
        .await?;
    let sections = Json(vec![IssueSection::Heading(HeadingBlock {
        content: "This week".into(),
    })]);
    let ready = create!(Issue::factory() { sections: sections }).recycle(&forge).await?;
    let queue = queue::fake();
    let scheduler = app
        .halogen()
        .tenant(&forge)
        .api(&editor)
        .scopes([Scope::Read, Scope::Actions]);

    let started = scheduler
        .action::<SendIssue>(json!({ "selection": { "keys": [ready.id.to_string()] } }))
        .await;
    started.assert_accepted();
    let location = started.header("location").expect("the run's URL").to_owned();
    assert_eq!(started.json()["run"], location);
    queue.assert_action_queued::<SendIssue>().assert_bulk_batch(1);
    assert_eq!(Issue::find_or_fail(ready.id).await?.status, IssueStatus::Draft);

    let going = scheduler.run(&location).await;
    going.assert_ok();
    assert_eq!(going.json()["action"], "send-issue");
    assert_eq!(going.json()["status"], "queued");
    assert!(going.json().get("records").is_none());

    // Another member of staff, even one who sends issues too, finds no run of theirs there.
    let colleague = staff(Role::Editor).await?;
    app.halogen()
        .tenant(&forge)
        .api(&colleague)
        .run(&location)
        .await
        .assert_problem_status(404);

    let (jobs, finished) = queue.queued_run::<IssueResource, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    let _notifications = notification::fake();
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    assert_eq!(Issue::find_or_fail(ready.id).await?.status, IssueStatus::Sent);

    let ended = scheduler.run(&location).await;
    ended.assert_ok();
    assert_eq!(ended.json()["status"], "finished");
    assert_eq!(ended.json()["progress"], 100);
    assert_eq!(
        ended.json()["records"],
        json!([{ "key": ready.id.to_string(), "outcome": "succeeded" }])
    );
    Ok(())
}
