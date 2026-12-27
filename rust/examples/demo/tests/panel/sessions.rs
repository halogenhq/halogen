//! The panel's session: the writes of a staff member's session run one at a time, while a poll only
//! reads it. So a post's save and the poll of the posts list overlap with neither writing back a
//! session that the other changed, the save's toast waits for the page, and the bell's polls keep no
//! idle tab logged in, where the searches of someone at work do. A save that the ended session
//! refuses passes once its user logs in again.

use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::testing::prelude::*;
use halogen::testing::{FormData, app_authentication_code};
use laravel::task;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::Value;

use crate::support::{draft, forge, staff};

/// The times that the page of `response` shows the toast `title`.
fn toasts(response: &TestResponse, title: &str) -> usize {
    let page = response.assert_inertia();
    let toasts = page.page().flash.get("toasts").and_then(Value::as_array);
    toasts.map_or(0, |toasts| {
        toasts.iter().filter(|toast| toast["title"] == title).count()
    })
}

/// `request` as a partial reload of `component`'s `props`, as a poll sends it.
async fn reload(app: &Application, request: TestRequest, component: &str, props: &str) -> TestRequest {
    request
        .header("x-inertia", "true")
        .header("x-inertia-version", app.halogen::<User>().asset_version().await)
        .header("x-inertia-partial-component", component)
        .header("x-inertia-partial-data", props)
}

#[laravel::test]
async fn a_post_saved_while_its_list_polls_shows_its_toast_on_its_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Borrowing in async Rust").await?;
    let session = app.get("/admin/forge").acting_as_past_challenge(&editor).await;
    session.assert_ok();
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
        .acting_as_past_challenge(&editor)
        .with_cookies_from(&session)
        .from(&edit)
        .into_future();
    let list = async || {
        let list = posts
            .index::<PostResource>()
            .acting_as_past_challenge(&editor)
            .with_cookies_from(&session);
        reload(&app, list, "Halogen/Resources/Index", "records").await
    };
    let during = list().await.into_future();
    let (saved, polled) = task::join!(save, during);
    saved.assert_redirect_to(&edit);
    polled.assert_ok();
    let after = list().await.await;
    after.assert_ok();

    let landed = app
        .get(&edit)
        .acting_as_past_challenge(&editor)
        .with_cookies_from(&session)
        .await;
    landed.assert_ok();
    assert_eq!(
        [&polled, &after, &landed].map(|response| toasts(response, "Post saved")),
        [0, 0, 1]
    );
    assert_eq!(
        Post::find_or_fail(post.id).await?.title,
        "Borrowing in async Rust, revised"
    );
    Ok(())
}

/// The dashboard after an editor's login, with the browser's cookies.
async fn log_in(app: &Application) -> laravel::Result<TestResponse> {
    let editor = staff(Role::Editor).await?;
    let login = app
        .post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await;
    let session = app
        .post("/admin/multi-factor-authentication/challenge")
        .with_cookies_from(&login)
        .json(json!({ "provider": "app", "code": app_authentication_code(&editor) }))
        .await;
    let page = app.get("/admin/forge").with_cookies_from(&session).await;
    page.assert_ok();
    Ok(page)
}

#[laravel::test]
async fn searches_on_a_list_keep_their_user_logged_in(app: Application) -> laravel::Result<()> {
    let mut page = log_in(&app).await?;
    for search in ["async", "borrow"] {
        app.travel(20.minutes());
        let list = app
            .get(format!("/admin/forge/posts?search={search}"))
            .with_cookies_from(&page);
        page = reload(&app, list, "Halogen/Resources/Index", "records")
            .await
            .header("x-halogen-save-session", "true")
            .await;
        page.assert_ok();
    }
    Ok(())
}

#[laravel::test]
async fn the_bells_polls_keep_no_idle_tab_logged_in(app: Application) -> laravel::Result<()> {
    let page = log_in(&app).await?;
    let bell = async || {
        let dashboard = app.get("/admin/forge").with_cookies_from(&page);
        reload(&app, dashboard, "Halogen/Dashboard", "unreadDatabaseNotificationsCount")
            .await
            .await
    };

    app.travel(20.minutes());
    bell().await.assert_ok();
    app.travel(20.minutes());
    bell()
        .await
        .assert_unauthorized()
        .assert_json(json!({ "reason": "idle" }));
    Ok(())
}

#[laravel::test]
async fn a_save_refused_in_an_ended_session_passes_once_its_user_logs_in_again(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let post = draft(&staff(Role::Editor).await?, "Borrowing in async Rust").await?;
    let save = async |page: &TestResponse| {
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(
                post.id,
                FormData::new()
                    .set(Post::title, "Borrowing in async Rust, revised")
                    .set(Post::excerpt, post.excerpt.clone())
                    .set(Post::cover_licensed, post.cover_licensed),
            )
            .header("x-inertia", "true")
            .from(&app.halogen().tenant(&forge).edit_url::<PostResource>(post.id))
            .with_cookies_from(page)
            .await
    };

    let page = log_in(&app).await?;
    app.travel(3.hours());
    save(&page).await.assert_unauthorized();
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Borrowing in async Rust");
    // A page without changes visits itself, so that the login leads back to it.
    app.get("/admin/forge")
        .with_cookies_from(&page)
        .await
        .assert_redirect_to("/admin/login")
        .assert_session_has("url.intended", "http://localhost/admin/forge");

    save(&log_in(&app).await?).await.assert_redirect();
    assert_eq!(
        Post::find_or_fail(post.id).await?.title,
        "Borrowing in async Rust, revised"
    );
    Ok(())
}
