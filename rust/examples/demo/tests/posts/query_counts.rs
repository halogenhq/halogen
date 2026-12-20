//! What the posts' pages ask the database for: a partial reload of the list, such as the bell's,
//! the sidebar's badges' or the weekly chart's, runs only its own prop's queries, a visit from a
//! page that has the sidebar and the same schema sends neither again, though the list reads its
//! filters' related records on each visit, the list reads its authors once for the pages that their
//! names link to, and its file reads the authors' and sections' names alone, through the posts'
//! relations.

use std::sync::{Arc, Mutex};

use app::admin::resources::PostResource;
use app::models::{Category, Post, Role, Stage, Tag, User};
use halogen::action::DeleteBulkAction;
use halogen::table::SortDirection;
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::edit_of;
use crate::support::{forge, names, staff};

/// The SQL of the queries from now on, read as `Queries` reads it: in lowercase, with its
/// identifiers unquoted, so that one assertion fits every engine.
pub(crate) struct Log(Arc<Mutex<Vec<String>>>);

impl Log {
    pub(crate) fn start() -> Self {
        let log = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&log);
        laravel::db::listen(move |query| {
            let sql = query.sql.to_lowercase().replace(['"', '`'], "");
            seen.lock().unwrap().push(sql);
        });
        Self(log)
    }

    /// The queries since the last call, each of which must read one of `tables`, and each of
    /// `tables` once, besides those that open every request under The Forge: the title by its slug,
    /// the user's place on its staff, and what their roles grant in it, which the Permissions plugin
    /// reads once for the request.
    #[track_caller]
    fn assert_read(&self, tables: &[&str]) {
        let queries: Vec<String> = std::mem::take(&mut *self.0.lock().unwrap())
            .into_iter()
            .filter(|sql| {
                ![
                    "publications",
                    "model_has_roles",
                    "roles",
                    "role_has_permissions",
                    "permissions",
                ]
                .iter()
                .any(|table| names(sql, table))
            })
            .collect();
        assert_eq!(queries.len(), tables.len(), "{queries:#?}");
        for table in tables {
            assert_eq!(
                queries.iter().filter(|sql| names(sql, table)).count(),
                1,
                "one query reads {table}: {queries:#?}"
            );
        }
    }

    /// The queries since the last call.
    pub(crate) fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

/// An editor, their published post, and the posts list as they see it.
async fn list(app: &Application) -> laravel::Result<(User, Post, AssertableHalogenPage)> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    Ok((editor, post, page))
}

#[laravel::test]
async fn the_bell_counts_only_the_unread_notifications(app: Application) -> laravel::Result<()> {
    let (_, _, list) = list(&app).await?;
    let log = Log::start();
    list.reload_only(&["unreadDatabaseNotificationsCount"])
        .await
        .equals("unreadDatabaseNotificationsCount", 0);
    log.assert_read(&["notifications"]);
    Ok(())
}

#[laravel::test]
async fn the_badges_count_only_what_they_show(app: Application) -> laravel::Result<()> {
    let (_, _, list) = list(&app).await?;
    let log = Log::start();
    list.reload_only(&["navigationBadges"]).await.has("navigationBadges");
    // The Comments badge counts the comments to review, and the Calendar's this week's meetups.
    log.assert_read(&["comments", "meetups"]);
    Ok(())
}

#[laravel::test]
async fn the_tabs_badges_are_counted_in_one_query(app: Application) -> laravel::Result<()> {
    let (_, _, list) = list(&app).await?;
    let log = Log::start();
    list.reload_only(&["tabCounts"])
        .await
        .equals("tabCounts", json!({ "needs_review": 0, "scheduled": 0 }));
    log.assert_read(&["posts"]);
    Ok(())
}

#[laravel::test]
async fn the_groups_of_a_page_are_summed_in_one_query(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    for stage in [Stage::Pitch, Stage::Draft, Stage::Ready] {
        create!(Post::factory() { user: &admin, stage: stage, fee: 100 })
            .recycle(&forge)
            .await?;
    }
    let visit = |group: &'static str| {
        app.halogen()
            .tenant(&forge)
            .query([("group", group)])
            .index::<PostResource>()
            .acting_as_past_challenge(&admin)
    };
    visit("").await.assert_halogen();
    let log = Log::start();
    visit("").await.assert_halogen().equals("groups", Value::Null);
    let plain = log.take();
    visit("stage").await.assert_halogen().has_count("groups", 3);
    let grouped = log.take();
    assert_eq!(grouped.len(), plain.len() + 1, "{grouped:#?}");
    Ok(())
}

#[laravel::test]
async fn the_weekly_chart_counts_only_its_posts(app: Application) -> laravel::Result<()> {
    let (_, _, list) = list(&app).await?;
    let log = Log::start();
    list.reload_only(&["widget:posts-per-week"])
        .await
        .has("widget:posts-per-week");
    // The chart stacks its weeks by section, so it reads the sections, and then their posts.
    log.assert_read(&["categories", "posts"]);
    Ok(())
}

#[laravel::test]
async fn a_save_reads_the_tags_it_links_no_more_once_they_are_linked(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (editor, post, _) = list(&app).await?;
    let rust = create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    let react = create!(Tag {
        publication: &forge,
        name: "React",
        handle: "react"
    })
    .await?;
    post.tags().attach([&rust]).await?;
    let log = Log::start();
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set_relationship(Post::tags, [react.id]))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let reads: Vec<String> = log
        .take()
        .into_iter()
        .filter(|sql| sql.starts_with("select") && names(sql, "post_tag"))
        .collect();
    // To validate the field, to tell what changes, and for the sync itself.
    assert_eq!(reads.len(), 3, "{reads:#?}");
    Ok(())
}

#[laravel::test]
async fn the_tags_are_labelled_with_one_query(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (editor, post, _) = list(&app).await?;
    let mut tags = Vec::new();
    for (name, handle) in [("Rust", "rust"), ("Laravel", "laravel"), ("React", "react")] {
        tags.push(
            create!(Tag {
                publication: &forge,
                name: name,
                handle: handle
            })
            .await?,
        );
    }
    post.tags()
        .attach(tags.iter().map(|tag| tag.id).collect::<Vec<_>>())
        .await?;
    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();

    let log = Log::start();
    edit.reload_only(&["optionLabels"])
        .await
        .has_count("optionLabels.tags", 3);
    // The edit page reads the linked tags through the join table; their labels, one `in (..)` query.
    let labels: Vec<String> = log
        .take()
        .into_iter()
        .filter(|sql| names(sql, "post_tags") && !names(sql, "post_tag"))
        .collect();
    assert_eq!(labels.len(), 1, "{labels:#?}");
    assert!(labels[0].contains(" in ("), "{labels:#?}");
    Ok(())
}

#[laravel::test]
async fn a_visit_between_the_posts_pages_sends_the_schema_and_the_sidebar_once(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let (editor, post, list) = list(&app).await?;
    let page = list.page();
    for prop in ["resource", "panel.navigation", "panel.userMenu"] {
        assert!(
            page.metadata.once_props.values().any(|state| state.prop == prop),
            "the browser keeps {prop}"
        );
    }
    let mut kept: Vec<String> = page.metadata.once_props.keys().cloned().collect();
    let visit = |url: String, kept: &[String]| {
        app.get(url)
            .acting_as_past_challenge(&editor)
            .header("x-inertia", "true")
            .header("x-inertia-version", &page.version)
            .header("x-inertia-except-once-props", kept.join(","))
    };

    // A post's pages send the list's schema, which the browser keeps, and the sidebar.
    let edit = visit(app.halogen().tenant(&forge).edit_url::<PostResource>(post.id), &kept)
        .await
        .assert_halogen();
    edit.missing("resource")
        .has("record")
        .missing("panel.navigation")
        .missing("panel.userMenu");
    kept.extend(edit.page().metadata.once_props.keys().cloned());
    visit(app.halogen().tenant(&forge).create_url::<PostResource>(), &kept)
        .await
        .assert_halogen()
        .missing("resource");

    // Back on the list, the schema isn't sent again, but its filters offer the sections as they are
    // now: one filed since, one renamed and one deleted.
    let mut news = Category::create()
        .publication_id(forge.id)
        .name("News")
        .slug("news")
        .await?;
    let opinion = Category::create()
        .publication_id(forge.id)
        .name("Opinion")
        .slug("opinion")
        .await?;
    let back = || async {
        visit(app.halogen().tenant(&forge).index_url::<PostResource>(), &kept)
            .await
            .assert_halogen()
    };
    let categories = |list: &AssertableHalogenPage| {
        list.prop("filters")
            .and_then(Value::as_array)
            .and_then(|filters| filters.iter().find(|filter| filter["name"] == "category"))
            .map(|filter| filter["options"].clone())
    };
    let list = back().await;
    list.missing("resource")
        .missing("panel.navigation")
        .has_count("records.data", 1);
    assert_eq!(
        categories(&list),
        Some(json!({ news.id.to_string(): "News", opinion.id.to_string(): "Opinion" }))
    );
    news.update().name("Newsroom").await?;
    opinion.delete().await?;
    assert_eq!(
        categories(&back().await),
        Some(json!({ news.id.to_string(): "Newsroom" }))
    );
    Ok(())
}

#[laravel::test]
async fn the_list_reads_its_authors_once_for_their_links_and_its_file_their_names_alone(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = Category::create()
        .publication_id(forge.id)
        .name("News")
        .slug("news")
        .await?;
    for (name, title) in [("Zoe Writer", "By Zoe"), ("Ann Writer", "By Ann")] {
        let writer = create!(User::factory().has(User::publications, &forge).author() { name: name }).await?;
        create!(Post::factory() { user: &writer, title: title, category_id: news.id })
            .recycle(&forge)
            .await?;
    }
    // Each name comes through the post's relation as the one value of an aggregate, so that no
    // author's password or token leaves the database for a file that holds their name.
    let titles = |queries: &[String], table: &str| -> usize {
        queries
            .iter()
            .filter(|sql| names(sql, table) && sql.contains("max("))
            .count()
    };
    // The Author filter's options are whole writers, which its label reads, so the check is of the rows' authors.
    let whole_users = |queries: &[String]| -> Vec<String> {
        queries
            .iter()
            .filter(|sql| names(sql, "users") && sql.contains("users.id in (") && names(sql, "password"))
            .cloned()
            .collect()
    };

    let log = Log::start();
    let by_author = app
        .halogen()
        .tenant(&forge)
        .sort_relationship(Post::user, User::name, SortDirection::Asc);
    by_author
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("records.data.0.title", "By Ann")
        .equals("records.data.0.user__name", "Ann Writer")
        .equals("records.data.1.user__name", "Zoe Writer")
        .equals("records.data.1.$cells.category_id.label", "News");
    let queries = log.take();
    assert_eq!(
        titles(&queries, "users"),
        1,
        "one query reads the page's authors' names: {queries:#?}"
    );
    // The section cell, a select, labels the sections that the page's posts are filed under, all
    // read by one `in (..)` query.
    let sections = queries
        .iter()
        .filter(|sql| names(sql, "categories") && sql.contains(" in ("))
        .count();
    assert_eq!(sections, 1, "one query labels the page's sections: {queries:#?}");
    // The staff's policy reads each author whom a name links to.
    assert_eq!(
        whole_users(&queries).len(),
        1,
        "one query links the page's authors: {queries:#?}"
    );

    let file = by_author.export_rows::<PostResource>(&editor).await?;
    let author = file[0]
        .iter()
        .position(|cell| cell == "Author")
        .expect("the Author column");
    let authors: Vec<&str> = file[1..].iter().map(|row| row[author].as_str()).collect();
    assert_eq!(authors, ["Ann Writer", "Zoe Writer"]);
    let queries = log.take();
    assert!(
        titles(&queries, "users") > 0,
        "the file reads its authors' names: {queries:#?}"
    );
    assert_eq!(whole_users(&queries), Vec::<String>::new());
    Ok(())
}

#[laravel::test]
async fn a_posts_own_pages_load_it_for_no_heading_since_the_subheading_names_the_lists_shelf(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let (editor, post, _) = list(&app).await?;

    // The posts' `page_heading` reads no post, so the edit and View pages send no heading of their own,
    // whose prop would find the post a second time.
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .missing("heading");
    app.halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .missing("heading");
    Ok(())
}

#[laravel::test]
async fn a_selection_of_every_match_reads_the_posts_keys_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mut posts = Vec::new();
    for _ in 0..4 {
        posts.push(create!(Post::factory() { user: &editor }).recycle(&forge).await?.id);
    }
    let kept = posts.swap_remove(1);
    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();

    let log = Log::start();
    app.halogen()
        .tenant(&forge)
        .call_bulk_action_on_matching_except::<PostResource, DeleteBulkAction>([kept], ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let selected: Vec<String> = log
        .take()
        .into_iter()
        .filter(|sql| sql.starts_with("select") && names(sql, "posts") && sql.contains("order by posts.id"))
        .collect();
    assert!(
        matches!(&selected[..], [sql] if sql.starts_with("select posts.id from posts") && !names(sql, "title")),
        "one query reads the selection's keys: {selected:#?}"
    );
    assert_eq!(Post::query().pluck(Post::id).await?, [kept]);
    Ok(())
}
