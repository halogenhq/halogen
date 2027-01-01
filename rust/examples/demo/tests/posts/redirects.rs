//! The Redirects plugin: a renamed post keeps its old link, which leads straight to the post's latest until another
//! post takes the address, and the editors manage the website's redirects.

use app::admin::navigation::WebsiteCluster;
use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::Status;
use halogen::table::SortDirection;
use halogen::testing::prelude::*;
use halogen_redirects::{Redirect, RedirectStatus};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{Masthead, draft, edit_of, forge, staff};

type RedirectResource = halogen_redirects::RedirectResource<User>;

/// Retitles `post` from the post form, as `editor`.
async fn retitle(app: &Application, editor: &User, post: &Post, title: &str) -> laravel::Result<()> {
    let forge = forge().await?;
    let post = Post::find_or_fail(post.id).await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, title))
        .acting_as_past_challenge(editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Post saved");
    Ok(())
}

/// The old links and where each leads, oldest first.
async fn links() -> laravel::Result<Vec<(String, String)>> {
    let redirects = Redirect::query().order_by(Redirect::id).get().await?;
    Ok(redirects
        .into_iter()
        .map(|redirect| (redirect.from_path, redirect.to_path))
        .collect())
}

fn link(from: &str, to: &str) -> (String, String) {
    (from.to_owned(), to.to_owned())
}

#[laravel::test]
async fn a_renamed_post_keeps_its_old_link(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Rust in 2026").await?;

    retitle(&app, &editor, &post, "Rust in 2027").await?;

    assert_eq!(Redirect::of(&post).await?.len(), 1);
    // A save that keeps the headline keeps no other link.
    retitle(&app, &editor, &post, "Rust in 2027").await?;
    assert_eq!(
        links().await?,
        [link("/read/forge/rust-in-2026", "/read/forge/rust-in-2027")]
    );
    Ok(())
}

#[laravel::test]
async fn every_old_link_leads_straight_to_the_latest(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "First take").await?;

    retitle(&app, &editor, &post, "Second take").await?;
    retitle(&app, &editor, &post, "Third take").await?;
    assert_eq!(
        links().await?,
        [
            link("/read/forge/first-take", "/read/forge/third-take"),
            link("/read/forge/second-take", "/read/forge/third-take"),
        ],
        "a reader of the first link takes one redirect"
    );

    // Back to the first headline, whose link is the post's again.
    retitle(&app, &editor, &post, "First take").await?;
    assert_eq!(
        links().await?,
        [
            link("/read/forge/second-take", "/read/forge/first-take"),
            link("/read/forge/third-take", "/read/forge/first-take"),
        ]
    );
    Ok(())
}

#[laravel::test]
async fn the_longest_headline_keeps_its_link(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Short take").await?;
    let (longest, other) = ("x".repeat(255), "y".repeat(255));

    retitle(&app, &editor, &post, &longest).await?;
    retitle(&app, &editor, &post, &other).await?;
    retitle(&app, &editor, &post, "Short take").await?;
    assert_eq!(
        links().await?,
        [
            link(&format!("/read/forge/{longest}"), "/read/forge/short-take"),
            link(&format!("/read/forge/{other}"), "/read/forge/short-take"),
        ]
    );
    Ok(())
}

#[laravel::test]
async fn a_post_takes_the_old_address_of_another(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let renamed = draft(&masthead.editor, "Old take").await?;
    retitle(&app, &masthead.editor, &renamed, "New take").await?;
    let mine = draft(&masthead.editor, "Mine").await?;

    retitle(&app, &masthead.editor, &mine, "Old take").await?;

    assert_eq!(
        links().await?,
        [link("/read/forge/mine", "/read/forge/old-take")],
        "the address is a page's again"
    );
    Ok(())
}

#[laravel::test]
async fn editors_manage_the_redirects_and_viewers_see_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    let old_feed = create!(Redirect::factory() { from_path: "/rss", to_path: "/feed" }).await?;

    for (role, user) in masthead.members() {
        let list = app
            .halogen()
            .tenant(&forge)
            .in_cluster::<WebsiteCluster>()
            .index::<RedirectResource>()
            .acting_as_past_challenge(user)
            .await;
        match role {
            Role::Admin | Role::Editor | Role::Viewer => {
                list.assert_halogen()
                    .resource_at::<RedirectResource>("website/redirects")
                    .assert_can_see_table_records([old_feed.id]);
            }
            _ => {
                list.assert_forbidden();
            }
        }
    }
    let about = || {
        FormData::new()
            .set(Redirect::from_path, "https://theforge.example/about-us/?ref=footer")
            .set(Redirect::to_path, "/about")
            .set(Redirect::status, RedirectStatus::Permanent)
    };
    app.halogen()
        .tenant(&forge)
        .in_cluster::<WebsiteCluster>()
        .store::<RedirectResource>(about())
        .acting_as_past_challenge(&masthead.viewer)
        .from("/admin/forge/website/redirects")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can't change the redirects.");
    app.halogen()
        .tenant(&forge)
        .in_cluster::<WebsiteCluster>()
        .store::<RedirectResource>(about())
        .acting_as_past_challenge(&masthead.editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Redirect created");
    app.get("/about-us?ref=mail")
        .await
        .assert_status(301)
        .assert_header("location", "/about?ref=mail");
    Ok(())
}

#[laravel::test]
async fn the_old_links_are_searched_and_sorted_as_written(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let lower =
        create!(Redirect::factory() { from_path: "/read/forge/pho_bo", to_path: "/read/forge/beef-noodles" }).await?;
    let upper = create!(Redirect::factory() { from_path: "/Read/forge/PHO", to_path: "/read/forge/noodles" }).await?;
    let accented =
        create!(Redirect::factory() { from_path: "/read/forge/phở", to_path: "/read/forge/noodle-soup" }).await?;
    let found = |search: &'static str| {
        app.halogen()
            .tenant(&forge)
            .in_cluster::<WebsiteCluster>()
            .search(search)
            .index::<RedirectResource>()
            .acting_as_past_challenge(&editor)
    };

    found("/read/forge/pho")
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([lower.id]);
    found("pho_bo")
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([lower.id]);
    found("pho%bo").await.assert_halogen().assert_count_table_records(0);
    found("PHO")
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([upper.id]);
    found("phở")
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([accented.id]);

    // By code point: upper case first, and an accented letter after every unaccented one.
    let sorted = app
        .halogen()
        .tenant(&forge)
        .in_cluster::<WebsiteCluster>()
        .sort(Redirect::from_path, SortDirection::Asc)
        .index::<RedirectResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let paths: Vec<&str> = sorted
        .prop("records.data")
        .and_then(serde_json::Value::as_array)
        .expect("the listed links")
        .iter()
        .map(|record| record["from_path"].as_str().expect("an old link"))
        .collect();
    assert_eq!(paths, ["/Read/forge/PHO", "/read/forge/pho_bo", "/read/forge/phở"]);
    Ok(())
}
