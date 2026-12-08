//! The Activity page, where admins review the day's changes and the board reads them: its filters by
//! actor, resource, event and date, and the entries that it leaves out of the records a viewer may
//! not see.

use app::admin::actions::Approve;
use app::admin::resources::{CommentResource, PostResource, SubscriberResource};
use app::models::{Post, Subscriber, User};
use halogen::testing::prelude::*;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::Value;

use crate::edit_of;
use crate::support::{ActingAsStaff, Masthead, draft, pending_comment};

/// The Activity page as `member` sees it with the query `pairs`, whose brackets the URL encodes.
async fn activity(app: &Application, member: &User, pairs: &[(&str, String)]) -> AssertableHalogenPage {
    let query: Vec<String> = pairs
        .iter()
        .map(|(key, value)| format!("{}={value}", key.replace('[', "%5B").replace(']', "%5D")))
        .collect();
    app.get(format!("/admin/activity?{}", query.join("&")))
        .acting_as_staff(member)
        .await
        .assert_halogen()
}

/// The resource and the event of each row of the page, in its order.
fn rows(page: &AssertableHalogenPage<()>) -> Vec<(String, String)> {
    page.prop("records.data")
        .and_then(Value::as_array)
        .expect("the page lists its rows")
        .iter()
        .map(|row| {
            (
                row["resource"].as_str().unwrap_or_default().to_owned(),
                row["event"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

fn sorted(mut rows: Vec<(String, String)>) -> Vec<(String, String)> {
    rows.sort();
    rows
}

fn row(resource: &str, event: &str) -> (String, String) {
    (resource.to_owned(), event.to_owned())
}

#[laravel::test]
async fn the_activity_page_filters_by_actor_resource_event_and_date(app: Application) -> laravel::Result<()> {
    let staff = Masthead::hire().await?;
    let _mail = mail::fake();
    let post = draft(&staff.author, "Lifetimes in practice").await?;
    let comment = pending_comment(&post).await?;

    // Ten days ago, an editor edited a post, and a moderator added a reader.
    app.halogen()
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Lifetimes, in practice"))
        .acting_as_staff(&staff.editor)
        .await
        .assert_redirect();
    app.halogen()
        .store::<SubscriberResource>(
            FormData::new()
                .set(Subscriber::email, "mai@example.com")
                .set(Subscriber::first_name, "Mai"),
        )
        .acting_as_staff(&staff.moderator)
        .await
        .assert_redirect();
    app.travel(10.days());
    // Today, the moderator approved a comment.
    app.halogen()
        .call_action::<CommentResource, Approve>(comment.id, ())
        .acting_as_staff(&staff.moderator)
        .from("/admin/comments")
        .await
        .assert_redirect();

    let admin = &staff.admin;
    assert_eq!(
        sorted(rows(&activity(&app, admin, &[]).await)),
        [
            row("comments", "approve"),
            row("posts", "reindexed"),
            row("posts", "updated"),
            row("subscribers", "created"),
        ]
    );
    let by_editor = activity(&app, admin, &[("filter[user_id][]", staff.editor.id.to_string())]).await;
    assert_eq!(
        sorted(rows(&by_editor)),
        [row("posts", "reindexed"), row("posts", "updated")]
    );
    let subscribers = activity(&app, admin, &[("filter[resource][]", "subscribers".to_owned())]).await;
    assert_eq!(rows(&subscribers), [row("subscribers", "created")]);
    let approvals = activity(&app, admin, &[("filter[event][]", "approve".to_owned())]).await;
    assert_eq!(rows(&approvals), [row("comments", "approve")]);

    let five_days_ago = laravel::now().minus(5.days()).date();
    let recent = activity(&app, admin, &[("filter[created_at]", format!("{five_days_ago}.."))]).await;
    assert_eq!(rows(&recent), [row("comments", "approve")]);
    let older = activity(&app, admin, &[("filter[created_at]", format!("..{five_days_ago}"))]).await;
    assert_eq!(
        sorted(rows(&older)),
        [
            row("posts", "reindexed"),
            row("posts", "updated"),
            row("subscribers", "created"),
        ]
    );

    // The search finds a record's entries by its key, as the link from its timeline does.
    let posts = [
        ("filter[resource][]", "posts".to_owned()),
        ("search", post.id.to_string()),
    ];
    assert_eq!(
        sorted(rows(&activity(&app, admin, &posts).await)),
        [row("posts", "reindexed"), row("posts", "updated")]
    );
    Ok(())
}

#[laravel::test]
async fn the_board_reads_the_activity_without_the_records_it_may_not_see(app: Application) -> laravel::Result<()> {
    let staff = Masthead::hire().await?;
    let _mail = mail::fake();
    let post = create!(Post::factory() { user: &staff.author }).await?;
    app.halogen()
        .update::<PostResource>(post.id, edit_of(&post).set(Post::fee, 900_000))
        .acting_as_staff(&staff.admin)
        .await
        .assert_redirect();
    app.halogen()
        .store::<SubscriberResource>(
            FormData::new()
                .set(Subscriber::email, "lan@example.com")
                .set(Subscriber::first_name, "Lan"),
        )
        .acting_as_staff(&staff.moderator)
        .await
        .assert_redirect();

    // Viewers read everything but the subscribers, whose entries the page leaves out, and the fee,
    // which their rows' changes leave out.
    let page = activity(&app, &staff.viewer, &[]).await;
    assert_eq!(
        sorted(rows(&page)),
        [row("posts", "reindexed"), row("posts", "updated")]
    );
    let props = serde_json::to_string(&page.page().props)?;
    assert!(
        !props.contains("lan@example.com"),
        "a viewer's page holds a reader's address"
    );
    assert!(!props.contains("900000"), "a viewer's page holds the fee");

    // Writers and moderators have no Activity page.
    for member in [&staff.author, &staff.moderator, &staff.editor] {
        app.get("/admin/activity")
            .acting_as_staff(member)
            .await
            .assert_forbidden();
    }
    Ok(())
}
