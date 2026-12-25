//! The Redirects plugin: a renamed post keeps its old link, which leads straight to the post's
//! latest, no writer takes a link that leads elsewhere, the editors keep the website's links, and
//! the staff check where a reader's link leads.

use app::admin::navigation::WebsiteCluster;
use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::Status;
use halogen::table::SortDirection;
use halogen::testing::prelude::*;
use halogen_redirects::{LinksOverview, Redirect, RedirectStatus};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{Masthead, draft, edit_of, forge, new_post, staff};

type RedirectResource = halogen_redirects::RedirectResource<User>;
type CheckLinkPage = halogen_redirects::CheckLinkPage<User>;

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

    app.assert_database_has(
        "redirects",
        json!({
            "post_id": post.id,
            "from_path": "/read/forge/rust-in-2026",
            "to_path": "/read/forge/rust-in-2027",
            "status": "moved_permanently",
        }),
    )
    .await;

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
async fn a_writer_takes_no_link_that_leads_elsewhere(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    let renamed = draft(&masthead.editor, "Old take").await?;
    retitle(&app, &masthead.editor, &renamed, "New take").await?;
    create!(Redirect::factory() { from_path: "/read/forge/spring-sale", to_path: "/subscribe" }).await?;
    let mine = draft(&masthead.contributor, "Mine").await?;
    let kept = links().await?;

    for (title, leads_to) in [("Old take", "/read/forge/new-take"), ("Spring sale", "/subscribe")] {
        let slug = title.to_lowercase().replace(' ', "-");
        let refusal = format!(
            "The address \"/read/forge/{slug}\" is an old link that leads to {leads_to}. Choose another title."
        );
        let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(mine.id);
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(mine.id, edit_of(&mine).set(Post::title, title))
            .acting_as_past_challenge(&masthead.contributor)
            .from(&edit)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Danger, &refusal);
        app.halogen()
            .tenant(&forge)
            .store::<PostResource>(new_post(&masthead.contributor, title))
            .acting_as_past_challenge(&masthead.contributor)
            .from("/admin/forge/posts/create")
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Danger, &refusal);
    }
    assert_eq!(links().await?, kept, "the links lead where they led");
    assert_eq!(Post::find_or_fail(mine.id).await?.title, "Mine");
    app.assert_database_missing("posts", json!({ "slug": "spring-sale" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn editors_keep_the_links_and_viewers_read_them(app: Application) -> laravel::Result<()> {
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
                    .assert_table_column_exists(Redirect::from_path)
                    .assert_can_see_table_records([old_feed.id]);
            }
            _ => {
                list.assert_forbidden();
            }
        }
    }

    app.halogen()
        .tenant(&forge)
        .in_cluster::<WebsiteCluster>()
        .store::<RedirectResource>(
            FormData::new()
                .set(Redirect::from_path, "https://theforge.example/about-us/?ref=footer")
                .set(Redirect::to_path, "/about")
                .set(Redirect::status, RedirectStatus::PermanentRedirect),
        )
        .acting_as_past_challenge(&masthead.editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Redirect created");
    app.assert_database_has(
        "redirects",
        json!({ "from_path": "/about-us", "to_path": "/about", "status": "permanent_redirect", "post_id": null }),
    )
    .await;

    // An old link is kept as Check a link reads one, by its path, and one path leads one way.
    app.halogen()
        .tenant(&forge)
        .in_cluster::<WebsiteCluster>()
        .submit::<CheckLinkPage>(FormData::new().set(LinksOverview::link, "/about-us/"))
        .acting_as_past_challenge(&masthead.editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "/about-us leads to /about, with a 308");
    for from in ["about-us/", "/rss"] {
        let refused = app
            .halogen()
            .tenant(&forge)
            .in_cluster::<WebsiteCluster>()
            .store::<RedirectResource>(
                FormData::new()
                    .set(Redirect::from_path, from)
                    .set(Redirect::to_path, "/about"),
            )
            .acting_as_past_challenge(&masthead.editor)
            .header("accept", "application/json")
            .await;
        refused.assert_status(422);
        assert!(refused.json()["errors"].get("from_path").is_some(), "{from}");
    }
    app.halogen()
        .tenant(&forge)
        .in_cluster::<WebsiteCluster>()
        .store::<RedirectResource>(
            FormData::new()
                .set(Redirect::from_path, "/sponsors")
                .set(Redirect::to_path, "/about"),
        )
        .acting_as_past_challenge(&masthead.viewer)
        .from("/admin/forge/website/redirects")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The editors keep the website's links");
    app.assert_database_missing("redirects", json!({ "from_path": "/sponsors" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_readers_link_is_checked_by_its_path(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    create!(Redirect::factory() { from_path: "/read/forge/rust-in-2026", to_path: "/read/forge/rust-in-2027" }).await?;
    let check = |link: &str, user| {
        app.halogen()
            .tenant(&forge)
            .in_cluster::<WebsiteCluster>()
            .submit::<CheckLinkPage>(FormData::new().set(LinksOverview::link, link))
            .acting_as_past_challenge(user)
    };

    check(
        "https://theforge.example/read/forge/rust-in-2026/?utm_source=mail",
        &masthead.viewer,
    )
    .follow_redirects()
    .await
    .assert_halogen()
    .assert_notified(
        Status::Success,
        "/read/forge/rust-in-2026 leads to /read/forge/rust-in-2027, with a 301",
    );
    check("/read/forge/rust-in-2027", &masthead.editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Info, "/read/forge/rust-in-2027 has no redirect");

    app.halogen()
        .tenant(&forge)
        .in_cluster::<WebsiteCluster>()
        .page::<CheckLinkPage>()
        .acting_as_past_challenge(&masthead.editor)
        .await
        .assert_halogen()
        .equals("record.link", "/read/forge/rust-in-2027")
        .equals("record.answer", "/read/forge/rust-in-2027 has no redirect")
        .equals("record.post_links", "/read/…")
        .equals("record.kept", 1)
        .equals("page.submitLabel", "Check");
    for user in [&masthead.author, &masthead.moderator] {
        app.halogen()
            .tenant(&forge)
            .in_cluster::<WebsiteCluster>()
            .page::<CheckLinkPage>()
            .acting_as_past_challenge(user)
            .await
            .assert_forbidden();
        check("/read/forge/rust-in-2026", user).await.assert_forbidden();
    }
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
