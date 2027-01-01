//! What the posts' pages ask the database for, as Filament holds its tables' queries: a partial reload
//! of the list, such as the bell's, the sidebar's badges', the tabs' or the weekly chart's, a grouped
//! page, a save of the tags, their labels and the authors that the list links run as many queries
//! however many posts, comments, tags or writers there are. A visit from a page that has the
//! sidebar and the same schema sends neither again, though the list reads its filters' related records
//! on each visit, and the list's file reads the authors' names alone, through the posts' relations.

use std::sync::{Arc, Mutex};

use app::admin::resources::PostResource;
use app::models::{Category, Post, Publication, Role, Stage, Tag, User};
use halogen::action::DeleteBulkAction;
use halogen::table::SortDirection;
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{edit_of, forge, names, pending_comment, staff};

/// The SQL of the queries from now on, in lowercase, with its identifiers unquoted, so that one
/// check fits every engine.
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

    /// The queries since the last call.
    pub(crate) fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }

    /// Checks that `request` runs as many queries once The Forge has more posts as it did before.
    async fn assert_same_with_more_posts(&self, request: impl AsyncFn()) -> laravel::Result<()> {
        self.take();
        request().await;
        let few = self.take();
        more_posts(3).await?;
        self.take();
        request().await;
        let many = self.take();
        assert_eq!(many.len(), few.len(), "{many:#?}");
        Ok(())
    }
}

/// `count` more posts at The Forge, each by a writer of its own and with a comment to review, so that
/// a query run for each of them shows.
async fn more_posts(count: usize) -> laravel::Result<()> {
    let forge = forge().await?;
    for number in 0..count {
        let writer = create!(User::factory().has(User::publications, &forge).author() {
            name: format!("Writer {number}")
        })
        .await?;
        let post = create!(Post::factory().published() { user: &writer })
            .recycle(&forge)
            .await?;
        pending_comment(&post).await?;
    }
    Ok(())
}

/// `count` of The Forge's tags.
async fn tags(forge: &Publication, count: usize) -> laravel::Result<Vec<Tag>> {
    let mut tags = Vec::new();
    for number in 0..count {
        tags.push(
            create!(Tag {
                publication: forge,
                name: format!("Tag {number}"),
                handle: format!("tag-{number}")
            })
            .await?,
        );
    }
    Ok(tags)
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
async fn the_bell_counts_with_the_same_queries_however_many_posts(app: Application) -> laravel::Result<()> {
    let (_, _, list) = list(&app).await?;
    let bell = ["unreadDatabaseNotificationsCount"];
    list.reload_only(&bell)
        .await
        .equals("unreadDatabaseNotificationsCount", 0);
    Log::start()
        .assert_same_with_more_posts(async || {
            list.reload_only(&bell).await.has("unreadDatabaseNotificationsCount");
        })
        .await
}

#[laravel::test]
async fn the_badges_count_with_the_same_queries_however_many_posts(app: Application) -> laravel::Result<()> {
    let (_, _, list) = list(&app).await?;
    // The first count keeps the texts of the emails in the cache.
    list.reload_only(&["navigationBadges"]).await.has("navigationBadges");
    Log::start()
        .assert_same_with_more_posts(async || {
            list.reload_only(&["navigationBadges"]).await.has("navigationBadges");
        })
        .await
}

#[laravel::test]
async fn the_tabs_badges_count_with_the_same_queries_however_many_posts(app: Application) -> laravel::Result<()> {
    let (_, _, list) = list(&app).await?;
    list.reload_only(&["tabCounts"])
        .await
        .equals("tabCounts", json!({ "all": 1, "needs_review": 0, "scheduled": 0 }));
    Log::start()
        .assert_same_with_more_posts(async || {
            list.reload_only(&["tabCounts"]).await.has("tabCounts");
        })
        .await
}

#[laravel::test]
async fn the_groups_of_a_page_are_summed_with_the_same_queries_however_many_it_shows(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let file = async |stage: Stage| {
        create!(Post::factory() { user: &admin, stage: stage, fee: 100 })
            .recycle(&forge)
            .await
    };
    file(Stage::Pitch).await?;
    let grouped = || {
        app.halogen()
            .tenant(&forge)
            .query([("group", "stage")])
            .index::<PostResource>()
            .acting_as_past_challenge(&admin)
    };
    grouped().await.assert_halogen();
    let log = Log::start();
    grouped().await.assert_halogen().has_count("groups", 1);
    let one = log.take();
    file(Stage::Draft).await?;
    file(Stage::Ready).await?;
    log.take();
    grouped().await.assert_halogen().has_count("groups", 3);
    let three = log.take();
    assert_eq!(three.len(), one.len(), "{three:#?}");
    Ok(())
}

#[laravel::test]
async fn the_weekly_chart_counts_with_the_same_queries_however_many_posts(app: Application) -> laravel::Result<()> {
    let (_, _, list) = list(&app).await?;
    Log::start()
        .assert_same_with_more_posts(async || {
            list.reload_only(&["widget:posts-per-week"])
                .await
                .has("widget:posts-per-week");
        })
        .await
}

#[laravel::test]
async fn a_save_reads_its_tags_with_the_same_queries_however_many_it_links(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (editor, post, _) = list(&app).await?;
    let other = create!(Post::factory().published() { user: &editor })
        .recycle(&forge)
        .await?;
    let tags = tags(&forge, 8).await?;
    let ids = |tags: &[Tag]| tags.iter().map(|tag| tag.id).collect::<Vec<_>>();
    post.tags().attach(ids(&tags[..1])).await?;
    other.tags().attach(ids(&tags[1..4])).await?;
    let log = Log::start();
    // Each save links tags that its post doesn't have yet in place of those it has.
    let save = async |post: &Post, linked: Vec<i64>| {
        log.take();
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(post.id, edit_of(post).set_relationship(Post::tags, linked))
            .acting_as_past_challenge(&editor)
            .await
            .assert_redirect();
        log.take()
            .into_iter()
            .filter(|sql| sql.starts_with("select") && names(sql, "post_tag"))
            .count()
    };
    let one = save(&post, ids(&tags[4..5])).await;
    let three = save(&other, ids(&tags[5..8])).await;
    assert_eq!(three, one);
    Ok(())
}

#[laravel::test]
async fn the_tags_are_labelled_with_the_same_queries_however_many_there_are(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (editor, post, _) = list(&app).await?;
    let tags = tags(&forge, 3).await?;
    post.tags().attach([&tags[0]]).await?;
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
        .has_count("optionLabels.tags", 1);
    let one = log.take();
    post.tags().attach([&tags[1], &tags[2]]).await?;
    log.take();
    edit.reload_only(&["optionLabels"])
        .await
        .has_count("optionLabels.tags", 3);
    let three = log.take();
    assert_eq!(three.len(), one.len(), "{three:#?}");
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
async fn the_list_links_its_authors_with_the_same_queries_however_many_and_its_file_reads_their_names_alone(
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
    // The page reads its authors' names, links each to their staff page and labels its sections.
    let log = Log::start();
    log.assert_same_with_more_posts(async || {
        by_author
            .index::<PostResource>()
            .acting_as_past_challenge(&editor)
            .await
            .assert_halogen();
    })
    .await?;

    // Each name comes through the post's relation as the one value of an aggregate, so that no
    // author's password or token leaves the database for a file that holds their name.
    let file = by_author.export_rows::<PostResource>(&editor).await?;
    let author = file[0]
        .iter()
        .position(|cell| cell == "Author")
        .expect("the Author column");
    let authors: Vec<&str> = file[1..].iter().map(|row| row[author].as_str()).collect();
    assert_eq!(
        authors,
        ["Ann Writer", "Writer 0", "Writer 1", "Writer 2", "Zoe Writer"]
    );
    let queries = log.take();
    assert!(
        queries.iter().any(|sql| names(sql, "users") && sql.contains("max(")),
        "the file reads its authors' names: {queries:#?}"
    );
    // The Author filter's options are whole writers, which its label reads, so the check is of the rows' authors.
    let whole_users: Vec<&String> = queries
        .iter()
        .filter(|sql| names(sql, "users") && sql.contains("users.id in (") && names(sql, "password"))
        .collect();
    assert_eq!(whole_users, Vec::<&String>::new());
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
        !selected.is_empty()
            && selected
                .iter()
                .all(|sql| sql.starts_with("select posts.id from posts") && !names(sql, "title")),
        "the selection reads its keys alone: {selected:#?}"
    );
    assert_eq!(Post::query().pluck(Post::id).await?, [kept]);
    Ok(())
}
