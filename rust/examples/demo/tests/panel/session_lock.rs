//! The panel's session lock: the requests of a staff member's session run one at a time, so of a
//! post's save and the poll of the posts list, or a logout and the bell's poll, neither writes back
//! a session that the other changed meanwhile.

use app::admin::resources::PostResource;
use app::models::{Post, Role};
use halogen::testing::FormData;
use halogen::testing::prelude::*;
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{draft, forge, log_in, staff};

/// The times that the page of `response` shows the toast `title`.
fn toasts(response: &TestResponse, title: &str) -> usize {
    let page = response.assert_inertia();
    let toasts = page.page().flash.get("toasts").and_then(Value::as_array);
    toasts.map_or(0, |toasts| {
        toasts.iter().filter(|toast| toast["title"] == title).count()
    })
}

#[laravel::test]
async fn a_post_saved_while_its_list_polls_shows_its_toast_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Borrowing in async Rust").await?;
    let session = log_in(&app, &editor).await;
    let version = app.get("/admin/login").await.assert_inertia().page().version.clone();
    let posts = app.halogen().tenant(&forge);
    let edit = posts.edit_url::<PostResource>(post.id);

    let save = posts
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Borrowing in async Rust, revised")
                .set(Post::excerpt, post.excerpt.clone())
                .set(Post::cover_licensed, post.cover_licensed),
        )
        .with_cookies_from(&session)
        .from(&edit)
        .into_future();
    let poll = posts
        .index::<PostResource>()
        .with_cookies_from(&session)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .header("x-inertia-partial-component", "Halogen/Resources/Index")
        .header("x-inertia-partial-data", "records")
        .into_future();
    let (saved, polled) = task::join!(save, poll);
    saved.assert_redirect_to(&edit);
    polled.assert_ok();

    // Whichever ran first, the save's toast reaches the page once: on the poll that came after it, or
    // on the edit page that the save leads to.
    let landed = app.get(&edit).with_cookies_from(&session).await;
    landed.assert_ok();
    assert_eq!(toasts(&polled, "Post saved") + toasts(&landed, "Post saved"), 1);
    assert_eq!(
        Post::find_or_fail(post.id).await?.title,
        "Borrowing in async Rust, revised"
    );
    Ok(())
}

#[laravel::test]
async fn a_logout_while_the_bell_polls_stays_logged_out(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let session = log_in(&app, &editor).await;
    let version = app.get("/admin/login").await.assert_inertia().page().version.clone();

    let poll = app
        .halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .with_cookies_from(&session)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .header("x-inertia-partial-component", "Halogen/Resources/Index")
        .header("x-inertia-partial-data", "unreadDatabaseNotificationsCount")
        .into_future();
    let logout = app.post("/admin/logout").with_cookies_from(&session).into_future();
    let (_, logged_out) = task::join!(poll, logout);
    logged_out.assert_redirect_to("/admin/login");

    // The poll, before the logout or after it, never writes the logged-in session back.
    app.get("/admin/forge")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/admin/login");
    // An app's code passes once, so the next login answers the next period's.
    app.travel(1.minutes());
    log_in(&app, &editor).await.assert_redirect_to("/admin");
    Ok(())
}
