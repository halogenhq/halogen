//! The queue: its tabs and their counts, newest first, the older comments that load as it scrolls,
//! the exact-phrase search, the post and date filters, its empty state and polling that a moderator
//! may pause, its rows' Markdown and reader's email, and the pending
//! count in the sidebar, its rows that select on a click and expand to the whole comment, the spam
//! tinted, its cells level with the comment, and its cards on a phone.

use app::admin::actions::Approve;
use app::admin::resources::CommentResource;
use app::models::{Comment, CommentStatus, Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::tz::TimeZone;
use serde_json::Value;

use crate::support::ActingAsStaff;
use crate::support::{Queries, draft, forge, names, pending_comment, staff};

#[laravel::test]
async fn the_queue_opens_on_the_pending_comments_newest_first(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let older = pending_comment(&post).await?;
    let newer = pending_comment(&post).await?;
    let approved = create!(Comment::factory() { post: &post, status: CommentStatus::Approved })
        .recycle(&forge)
        .await?;
    let spam = create!(Comment::factory() { post: &post, status: CommentStatus::Spam })
        .recycle(&forge)
        .await?;

    let index = app
        .halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await;
    let page = index
        .assert_halogen()
        .equals(
            "resource.table.tabs",
            json!([
                { "name": "pending", "label": "Pending", "icon": "clock", "badgeCount": true, "badgeColor": "warning" },
                { "name": "approved", "label": "Approved", "icon": "check" },
                { "name": "spam", "label": "Spam", "icon": "shield-x", "badgeCount": true, "badgeColor": "danger" },
            ]),
        )
        .equals(
            "resource.table.defaultSort",
            json!({ "column": "created_at", "descending": true }),
        )
        .equals(
            "resource.table.defaultGroup",
            json!({ "column": "created_at", "descending": true }),
        )
        .equals("query.filters.tab", "pending")
        .equals("records.data.0.id", newer.id)
        .equals("records.data.1.id", older.id)
        .assert_can_not_see_table_records([approved.id, spam.id])
        .missing("tabCounts")
        .clone();
    // The counts load after the page, for the tabs that show one.
    page.deferred("default", &["tabCounts"])
        .load_deferred_props()
        .await
        .equals("tabCounts", json!({ "pending": 2, "spam": 1 }));

    for (tab, id) in [("approved", approved.id), ("spam", spam.id)] {
        app.halogen()
            .tenant(&forge)
            .query([("tab", tab)])
            .index::<CommentResource>()
            .acting_as_staff(&moderator)
            .await
            .assert_halogen()
            .equals("query.filters.tab", tab)
            .assert_can_see_table_records([id])
            .assert_count_table_records(1);
    }
    Ok(())
}

#[laravel::test]
async fn moderators_search_for_an_exact_phrase(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let phrase = create!(Comment::factory() { post: &post, body: "Buy cheap watches at our shop" })
        .recycle(&forge)
        .await?;
    let words = create!(Comment::factory() { post: &post, body: "Watches are never cheap, sadly" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .search("cheap watches")
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .assert_can_see_table_records([phrase.id])
        .assert_can_not_see_table_records([words.id]);
    Ok(())
}

#[laravel::test]
async fn the_post_filter_searches_the_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let author = staff(Role::Author).await?;
    let rust = draft(&author, "Rust news").await?;
    let go = draft(&staff(Role::Author).await?, "Go news").await?;
    pending_comment(&rust).await?;

    // The page carries no options: the filter loads them as the moderator types.
    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("filters.0.name", "post")
        .equals("filters.0.searchable", true)
        .equals(
            "filters.0.relationship",
            json!({ "name": "post", "titleAttribute": "title" }),
        )
        .missing("filters.0.options");

    let found = app
        .halogen()
        .tenant(&forge)
        .search("Rust")
        .filter_options::<CommentResource>("post")
        .acting_as_staff(&moderator)
        .await
        .assert_ok()
        .json();
    assert_eq!(found, json!([{ "value": rust.id.to_string(), "label": "Rust news" }]));
    // The chips label the chosen posts by key.
    let chosen = app
        .halogen()
        .tenant(&forge)
        .query([("values[]", go.id.to_string()), ("values[]", "0".to_owned())])
        .filter_options::<CommentResource>("post")
        .acting_as_staff(&moderator)
        .await
        .json();
    assert_eq!(chosen, json!([{ "value": go.id.to_string(), "label": "Go news" }]));

    app.halogen()
        .tenant(&forge)
        .filter_relationship(Comment::post, go.id)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .assert_count_table_records(0);

    // A writer's options keep to the posts they may see.
    let own = app
        .halogen()
        .tenant(&forge)
        .filter_options::<CommentResource>("post")
        .acting_as_staff(&author)
        .await
        .json();
    assert_eq!(own, json!([{ "value": rust.id.to_string(), "label": "Rust news" }]));
    Ok(())
}

#[laravel::test]
async fn the_date_filter_keeps_the_comments_of_a_range_of_days(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let today = pending_comment(&post).await?;
    let hanoi = TimeZone::get("Asia/Ho_Chi_Minh")?;
    let day = today.created_at.to_zoned_datetime(hanoi).date().to_string();

    for (range, count) in [
        (format!("{day}..{day}"), 1),
        (format!("..{day}"), 1),
        ("2000-01-01..2000-01-31".to_owned(), 0),
    ] {
        app.halogen()
            .tenant(&forge)
            .filter(Comment::created_at, &range)
            .index::<CommentResource>()
            .acting_as_staff(&moderator)
            .await
            .assert_halogen()
            .assert_count_table_records(count);
    }
    Ok(())
}

#[laravel::test]
async fn the_date_filters_days_are_those_of_the_moderators_zone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    // 20:00 UTC on 4 March: 03:00 on 5 March in Hanoi, 21:00 on 4 March in Berlin.
    let received: Timestamp = "2026-03-04T20:00:00Z".parse()?;
    create!(Comment::factory() { post: &post, status: CommentStatus::Pending, created_at: received })
        .recycle(&forge)
        .await?;
    let hanoi = staff(Role::Moderator).await?;
    let berlin =
        create!(User::factory().has(User::publications, &forge).moderator() { timezone: Some("Europe/Berlin") })
            .await?;

    for (moderator, day, count) in [
        (&hanoi, "2026-03-05", 1),
        (&hanoi, "2026-03-04", 0),
        (&berlin, "2026-03-04", 1),
        (&berlin, "2026-03-05", 0),
    ] {
        app.halogen()
            .tenant(&forge)
            .filter(Comment::created_at, format!("{day}..{day}"))
            .index::<CommentResource>()
            .acting_as_staff(moderator)
            .await
            .assert_halogen()
            .assert_count_table_records(count);
    }
    Ok(())
}

#[laravel::test]
async fn the_queue_groups_its_comments_by_the_day_they_arrived_in_the_moderators_zone(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    // In Hanoi, 20:00 UTC on 4 March is already 5 March, the day of the 23:00 comment too.
    let mut received = Vec::new();
    for at in ["2026-03-04T08:00:00Z", "2026-03-04T20:00:00Z", "2026-03-04T23:00:00Z"] {
        let created_at: Timestamp = at.parse()?;
        received.push(
            create!(Comment::factory() { post: &post, status: CommentStatus::Pending, created_at: created_at })
                .recycle(&forge)
                .await?,
        );
    }
    let hanoi = staff(Role::Moderator).await?;
    let berlin =
        create!(User::factory().has(User::publications, &forge).moderator() { timezone: Some("Europe/Berlin") })
            .await?;

    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&hanoi)
        .await
        .assert_halogen()
        .equals("query.group", json!({ "name": "created_at", "descending": true }))
        .equals("records.data.0.id", received[2].id)
        .equals("records.data.2.id", received[0].id)
        .equals(
            "groups",
            json!([
                { "key": "2026-03-05", "title": "2026-03-05", "start": 0, "count": 2 },
                { "key": "2026-03-04", "title": "2026-03-04", "start": 2, "count": 1 },
            ]),
        );
    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&berlin)
        .await
        .assert_halogen()
        .equals(
            "groups.0",
            json!({ "key": "2026-03-05", "title": "2026-03-05", "start": 0, "count": 1 }),
        )
        .equals(
            "groups.1",
            json!({ "key": "2026-03-04", "title": "2026-03-04", "start": 1, "count": 2 }),
        );
    // An empty `group` lists the queue ungrouped, and a group the table lacks is ignored.
    for group in ["", "body"] {
        app.halogen()
            .tenant(&forge)
            .query([("group", group)])
            .index::<CommentResource>()
            .acting_as_staff(&hanoi)
            .await
            .assert_halogen()
            .equals("query.group", Value::Null)
            .equals("groups", Value::Null);
    }
    Ok(())
}

/// The queue loads the older comments as a moderator scrolls past the last one: each page carries the
/// cursor of the next, and its rows, with what each allows, join those above them.
#[laravel::test]
async fn the_queue_loads_the_older_comments_as_it_scrolls(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    for _ in 0..11 {
        pending_comment(&post).await?;
    }
    let list = |cursor: Option<&str>| {
        let list = app.halogen().tenant(&forge);
        match cursor {
            Some(cursor) => list.query([("cursor", cursor)]),
            None => list,
        }
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
    };

    let first = list(None).await.assert_halogen();
    first
        .has_count("records.data", 10)
        .missing("records.total")
        .equals("resource.table.infiniteScroll", true);
    let metadata = &first.page().metadata;
    for merged in ["records.data", "can", "recordActions", "bulkActions", "groups"] {
        assert!(
            metadata.merge_props.iter().any(|prop| prop == merged),
            "{merged} merges"
        );
    }
    let scroll = &metadata.scroll_props["records"].metadata;
    assert_eq!(scroll.page_name, "cursor");
    let next = scroll
        .next_page
        .as_ref()
        .and_then(Value::as_str)
        .expect("an older page")
        .to_owned();
    list(Some(&next)).await.assert_halogen().has_count("records.data", 1);
    Ok(())
}

#[laravel::test]
async fn an_empty_queue_says_so_and_the_list_polls(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;

    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("resource.table.emptyStateHeading", "No comments yet")
        .equals(
            "resource.table.emptyStateDescription",
            "Comments show here once a reader writes one.",
        )
        .equals("resource.table.emptyStateIcon", "message-square")
        .equals("resource.table.pollingInterval", 30_000)
        .equals("resource.table.pollingToggle", true)
        .equals("resource.table.maxSelectableRecords", 500)
        .assert_count_table_records(0);
    Ok(())
}

#[laravel::test]
async fn rows_link_nowhere_since_moderation_happens_in_their_actions(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let comment = pending_comment(&draft(&staff(Role::Author).await?, "Rust 2027").await?).await?;

    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals(&format!("recordUrls.{}", comment.id), serde_json::Value::Null)
        .equals(&format!("can.{}", comment.id), json!(["view", "update", "delete"]));
    Ok(())
}

#[laravel::test]
async fn a_comment_reads_as_its_reader_formatted_it_and_its_scripts_never_reach_the_page(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    create!(Comment::factory() {
        post: &post,
        status: CommentStatus::Pending,
        author_email: "ada@example.com",
        body: "**Great** read, try `cargo fix`\n\n<script>steal()</script><img src=x onerror=\"steal()\">",
    })
    .recycle(&forge)
    .await?;

    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals(
            "records.data.0.body",
            "<p><strong>Great</strong> read, try <code>cargo fix</code></p>\n<img src=\"x\">",
        )
        .equals(
            "records.data.0.$cells.author_name",
            json!({ "description": "ada@example.com" }),
        )
        .equals("resource.table.recordActionsPosition", "beforeColumns");
    Ok(())
}

#[laravel::test]
async fn the_sidebar_counts_the_pending_comments(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let pending = [pending_comment(&post).await?, pending_comment(&post).await?];
    create!(Comment::factory() { post: &post, status: CommentStatus::Approved })
        .recycle(&forge)
        .await?;

    let dashboard = app.get("/admin/forge").acting_as_staff(&viewer).await;
    dashboard
        .assert_halogen()
        .missing("navigationBadges")
        .equals("panel.hasNavigationBadges", true)
        .reload_only(&["navigationBadges"])
        .await
        .equals(
            "navigationBadges",
            json!({ "/admin/forge/comments": { "label": "2", "color": "warning" } }),
        );

    // An empty queue has no badge.
    for mut comment in pending {
        comment.update().status(CommentStatus::Approved).await?;
    }
    app.get("/admin/forge")
        .acting_as_staff(&viewer)
        .await
        .assert_halogen()
        .reload_only(&["navigationBadges"])
        .await
        .equals("navigationBadges", json!({}));
    Ok(())
}

#[laravel::test]
async fn the_tab_badges_count_the_comments_without_listing_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    pending_comment(&post).await?;
    create!(Comment::factory() { post: &post, status: CommentStatus::Spam })
        .recycle(&forge)
        .await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .clone();
    let counts = Queries::matching(|sql| names(sql, "comments") && sql.starts_with("select count("));
    let reads = Queries::matching(|sql| names(sql, "comments"));
    page.deferred("default", &["tabCounts"])
        .load_deferred_props()
        .await
        .equals("tabCounts", json!({ "pending": 1, "spam": 1 }));
    // One count for each of the Pending and Spam badges, and no page of their comments.
    assert_eq!((counts.count(), reads.count()), (2, 2));
    Ok(())
}

#[laravel::test]
async fn a_row_selects_on_a_click_and_expands_to_the_whole_comment(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = create!(Comment::factory() { post: &post, status: CommentStatus::Pending, body: "All of it." })
        .recycle(&forge)
        .await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .query([("expand", comment.id)])
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("resource.table.recordClick", "select")
        .equals("resource.table.expandSingle", true)
        .equals("resource.table.expansion.components.0.name", "body")
        .equals(&format!("recordUrls.{}", comment.id), json!(null))
        // The expansion loads as its row expands, and never with the list.
        .missing("expansion")
        .clone();
    page.reload_only(&["expansion"])
        .await
        .equals("expansion.values.body", "All of it.");
    Ok(())
}

#[laravel::test]
async fn a_comments_status_and_time_sit_level_with_its_text_and_its_card_reads_as_the_queue(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;

    let index = app
        .halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen();
    let columns = index
        .prop("resource.table.columns")
        .and_then(Value::as_array)
        .expect("the table's columns");
    // A cell beside the comment's two lines keeps to the row's middle, so the status's select and the
    // time read level with the reader's name and the comment rather than above them (U19).
    let aligned: Vec<&str> = columns
        .iter()
        .filter(|column| column.get("verticalAlignment").is_some())
        .filter_map(|column| column["name"].as_str())
        .collect();
    assert!(aligned.is_empty(), "{aligned:?}");
    let places: Vec<(&str, &str)> = columns
        .iter()
        .filter_map(|column| Some((column["name"].as_str()?, column["card"].as_str()?)))
        .collect();
    assert_eq!(
        places,
        [
            ("author_name", "title"),
            ("body", "description"),
            ("status", "meta"),
            ("created_at", "meta")
        ]
    );
    Ok(())
}

#[laravel::test]
async fn spam_is_tinted(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let spam = create!(Comment::factory() { post: &post, status: CommentStatus::Spam })
        .recycle(&forge)
        .await?;
    let pending = pending_comment(&post).await?;

    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .assert_record_action_visible::<Approve>(pending.id)
        .missing("records.data.0.$color");

    app.halogen()
        .tenant(&forge)
        .query([("tab", "spam")])
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("records.data.0.id", spam.id)
        .equals("records.data.0.$color", "danger");
    Ok(())
}

#[laravel::test]
async fn the_received_filter_narrows_to_the_minute_of_the_moderators_zone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    // 20:00 UTC on 4 March: 03:00 on 5 March in Hanoi.
    let received: Timestamp = "2026-03-04T20:00:00Z".parse()?;
    create!(Comment::factory() { post: &post, status: CommentStatus::Pending, created_at: received })
        .recycle(&forge)
        .await?;
    let moderator = staff(Role::Moderator).await?;

    for (range, count) in [
        ("2026-03-05T03:00..2026-03-05T03:00", 1),
        ("2026-03-05T02:30..", 1),
        ("2026-03-05T03:01..2026-03-05", 0),
        ("2026-03-05..2026-03-05T02:59", 0),
    ] {
        app.halogen()
            .tenant(&forge)
            .filter(Comment::created_at, range)
            .index::<CommentResource>()
            .acting_as_staff(&moderator)
            .await
            .assert_halogen()
            .equals("resource.table.filters.1.hasTime", true)
            .assert_count_table_records(count);
    }
    Ok(())
}
