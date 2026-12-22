//! A moderator's sweep of the comment queue: each comment that a bulk approval reaches has its own
//! entry, and the sweep's entries share one batch.

use std::collections::BTreeSet;

use app::admin::actions::ApproveSelected;
use app::admin::resources::CommentResource;
use app::models::{ActivityEntry, Comment, Post, Role};
use halogen::testing::ActivityEvent;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

use crate::support::{forge, pending_comment, staff};

#[laravel::test]
async fn a_bulk_approve_of_twenty_comments_records_twenty_entries_with_one_batch(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().recycle(&forge).create().await?;
    let mut comments = Vec::new();
    for _ in 0..20 {
        comments.push(pending_comment(&post).await?.id);
    }

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<CommentResource, ApproveSelected>(comments.iter().copied(), ())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/comments")
        .await
        .assert_redirect_back();

    for comment in &comments {
        app.halogen()
            .tenant(&forge)
            .assert_activity_logged::<CommentResource>(comment, |entry| {
                entry.event == ActivityEvent::bulk_action::<ApproveSelected>()
                    && entry.actor.as_ref().is_some_and(|actor| actor.id == moderator.id)
                    && entry.changed(Comment::status)
            })
            .await;
    }
    let entries = ActivityEntry::query()
        .filter(ActivityEntry::event.eq("approve-selected"))
        .get()
        .await?;
    assert_eq!(entries.len(), 20);
    let batches: BTreeSet<_> = entries.iter().map(|entry| entry.batch.clone()).collect();
    assert_eq!(batches.len(), 1, "the sweep's entries share one batch: {batches:?}");
    assert!(batches.iter().all(Option::is_some));
    Ok(())
}

#[laravel::test]
async fn a_bulk_run_takes_its_records_in_the_order_of_the_selection(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = Post::factory().recycle(&forge).create().await?;
    let first = pending_comment(&post).await?.id;
    let second = pending_comment(&post).await?.id;
    let third = pending_comment(&post).await?.id;
    let selected = [third, first, second];

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<CommentResource, ApproveSelected>(selected, ())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/comments")
        .await
        .assert_redirect_back();

    let entries = ActivityEntry::query()
        .filter(ActivityEntry::event.eq("approve-selected"))
        .order_by(ActivityEntry::id.asc())
        .get()
        .await?;
    let keys: Vec<_> = entries.into_iter().filter_map(|entry| entry.record_key).collect();
    assert_eq!(keys, selected.map(|id| id.to_string()));
    Ok(())
}
