//! The year of activity that the magazine keeps: the schedule's `halogen:prune` deletes the older
//! entries, and no others, one run at a time.

use app::admin::resources::PostResource;
use app::models::{Post, Role};
use halogen::testing::ActivityEvent;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{cache, storage};

use crate::edit_of;
use crate::support::{draft, forge, staff};

#[laravel::test]
async fn halogen_prune_deletes_the_entries_past_a_year_and_no_others(app: Application) -> laravel::Result<()> {
    // The prune also empties the panel's files disk of what a year leaves stale, which would be every file that the
    // tests beside this one write there: a fake keeps it to this test's.
    let _local = storage::fake("local")?;
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let old = draft(&editor, "Last year's roundup").await?;
    let recent = draft(&editor, "This year's roundup").await?;

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(old.id, edit_of(&old).set(Post::title, "Last year's roundup, revised"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    app.travel(366.days());
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(
            recent.id,
            edit_of(&recent).set(Post::title, "This year's roundup, revised"),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    app.command("halogen:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 2 activity log entries written before ");
    app.halogen()
        .tenant(&forge)
        .assert_activity_not_logged::<PostResource>(&old.id)
        .await;
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&recent.id, |entry| entry.event == ActivityEvent::Updated)
        .await;

    // An entry a day short of the year stays.
    app.travel(364.days());
    app.command("halogen:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 0 activity log entries written before ");
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&recent.id, |entry| entry.event == ActivityEvent::Updated)
        .await;
    Ok(())
}

#[laravel::test]
async fn halogen_prune_leaves_the_entries_to_a_run_that_is_still_going(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let old = draft(&editor, "Last year's roundup").await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(old.id, edit_of(&old).set(Post::title, "Last year's roundup, revised"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    app.travel(366.days());

    // Another server's run, which holds the command's lock.
    let running = cache::lock("framework/command:13:halogen:prune", 6.hours())?;
    assert!(running.acquire().await?);
    app.command("halogen:prune")
        .await
        .assert_successful()
        .assert_output_contains("The [halogen:prune] command is already running.");
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&old.id, |entry| entry.event == ActivityEvent::Updated)
        .await;

    running.release().await?;
    app.command("halogen:prune").await.assert_successful();
    app.halogen()
        .tenant(&forge)
        .assert_activity_not_logged::<PostResource>(&old.id)
        .await;
    Ok(())
}
