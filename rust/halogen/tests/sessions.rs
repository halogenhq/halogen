//! A panel's session under requests that overlap: its writes and the user's visits, to a page or on
//! it, take turns and keep each other's changes, while a request that only reads the session waits
//! for none, undoes none, sets no cookie, keeps no idle session alive, and fails when its handler
//! writes. The notes are a fixture of these races, on routes of the host's own.

use halogen::testing::prelude::*;
use halogen::{Panel, any_user};
use laravel::task;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User};

fn notes(session: &Session) -> Vec<String> {
    session.get("notes").unwrap_or_default()
}

async fn index(session: Session) -> laravel::Result<String> {
    Ok(notes(&session).join(","))
}

async fn slow(session: Session) -> laravel::Result<String> {
    task::sleep(400.milliseconds()).await;
    Ok(notes(&session).join(","))
}

async fn seen(session: Session) -> laravel::Result<String> {
    session.put("seen", true);
    Ok(notes(&session).join(","))
}

async fn store(session: Session, Params(note): Params<String>) -> laravel::Result<String> {
    let mut notes = notes(&session);
    notes.push(note);
    task::sleep(100.milliseconds()).await;
    session.put("notes", &notes);
    Ok(notes.join(","))
}

fn create() -> Application {
    support::create(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .authenticated_routes(|route| {
                route.get("/notes", index);
                route.get("/notes/slow", slow);
                route.get("/notes/seen", seen);
                route.post("/notes/{note}", store);
            }),
    )
}

fn write(app: &Application, note: &str) -> TestRequest {
    app.post(&format!("/admin/notes/{note}")).acting_as(&EDITOR)
}

fn visit(app: &Application, path: &str) -> TestRequest {
    app.get(path).acting_as(&EDITOR)
}

async fn partial_reload(app: &Application, path: &str) -> TestRequest {
    visit(app, path)
        .header("x-inertia", "true")
        .header("x-inertia-version", app.halogen::<User>().asset_version().await)
        .header("x-inertia-partial-component", "Notes")
        .header("x-inertia-partial-data", "notes")
}

// As a filter's visit, which the user starts on the page.
async fn visit_on_the_page(app: &Application, path: &str) -> TestRequest {
    partial_reload(app, path).await.header("x-halogen-save-session", "true")
}

fn assert_sets_no_session(response: &TestResponse) {
    response
        .assert_cookie_missing(&laravel::config().session.cookie)
        .assert_cookie_missing("XSRF-TOKEN");
}

#[laravel::test(app = create)]
async fn two_overlapping_writes_keep_both_their_changes(app: Application) {
    let first = write(&app, "one").await;
    first.assert_ok();
    task::join!(
        write(&app, "two").with_cookies_from(&first).into_future(),
        write(&app, "three").with_cookies_from(&first).into_future(),
    );
    let kept = visit(&app, "/admin/notes").with_cookies_from(&first).await.text();
    let mut kept: Vec<&str> = kept.split(',').collect();
    kept.sort_unstable();
    assert_eq!(kept, ["one", "three", "two"]);
}

#[laravel::test(app = create)]
async fn a_partial_reload_waits_for_no_write(app: Application) {
    let first = write(&app, "one").await;
    let reload = partial_reload(&app, "/admin/notes").await;
    let (written, reloaded) = task::join!(
        write(&app, "two").with_cookies_from(&first).into_future(),
        reload.with_cookies_from(&first).into_future(),
    );
    written.assert_ok().assert_see("one,two");
    assert_eq!(
        reloaded.assert_ok().text(),
        "one",
        "the reload read the session before the write ended"
    );
    assert_sets_no_session(&reloaded);
}

#[laravel::test(app = create)]
async fn a_partial_reload_that_ends_after_a_write_undoes_nothing(app: Application) {
    let first = write(&app, "one").await;
    let reload = partial_reload(&app, "/admin/notes/slow").await;
    let (reloaded, written) = task::join!(
        reload.with_cookies_from(&first).into_future(),
        write(&app, "two").with_cookies_from(&first).into_future(),
    );
    assert_eq!(reloaded.assert_ok().text(), "one");
    written.assert_ok().assert_see("one,two");
    visit(&app, "/admin/notes")
        .with_cookies_from(&first)
        .await
        .assert_see("one,two");
}

#[laravel::test(app = create)]
async fn partial_reloads_keep_no_idle_session_alive(app: Application) {
    let first = write(&app, "one").await;
    app.travel(90.minutes());
    let reloaded = partial_reload(&app, "/admin/notes")
        .await
        .with_cookies_from(&first)
        .await;
    assert_eq!(reloaded.assert_ok().text(), "one");
    assert_sets_no_session(&reloaded);

    app.travel(90.minutes());
    let ended = visit(&app, "/admin/notes")
        .with_cookies_from(&first)
        .with_cookies_from(&reloaded)
        .await;
    assert_eq!(ended.assert_ok().text(), "");
}

#[laravel::test(app = create)]
async fn visits_keep_the_session_alive(app: Application) {
    let first = write(&app, "one").await;
    app.travel(90.minutes());
    let visited = visit(&app, "/admin/notes").with_cookies_from(&first).await;
    app.travel(90.minutes());
    let filtered = visit_on_the_page(&app, "/admin/notes")
        .await
        .with_cookies_from(&visited)
        .await;
    app.travel(90.minutes());
    let later = visit(&app, "/admin/notes").with_cookies_from(&filtered).await;
    assert_eq!(later.assert_ok().text(), "one");
}

#[laravel::test(app = create)]
async fn a_partial_reload_whose_handler_writes_the_session_fails(app: Application) {
    let first = write(&app, "one").await;
    let refused = partial_reload(&app, "/admin/notes/seen")
        .await
        .with_cookies_from(&first)
        .await;
    refused.assert_status(500);
    let error = refused.error().expect("the write's error").to_string();
    assert!(
        error.starts_with("`GET /admin/notes/seen` only reads the session, so what it wrote there is lost: `seen`."),
        "{error}"
    );
    visit(&app, "/admin/notes/seen")
        .with_cookies_from(&first)
        .await
        .assert_ok();
}
