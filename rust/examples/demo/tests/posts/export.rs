//! The posts' CSV export: the list as the editors plan with it and the syndication partners read it,
//! streamed during the request, in the list's scope, search, filters and sort, and over a queue batch
//! once the list is above the row cap. A search reads the posts it finds once, whatever plan
//! PostgreSQL makes of the list.

use app::admin::resources::PostResource;
use app::models::{Post, Publication, Role, Stage, Tag, User};
use halogen::events::ExportDownloaded;
use halogen::table::SortDirection;
use halogen::testing::prelude::*;
use halogen::testing::{ExportChoice, Of, TestPanel, assert_security_event};
use halogen::{Notification, Panel, any_user};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::{event, notification, queue, task};

use crate::support::{Queries, draft, forge, names, pending_comment, staff};

/// The rows of a CSV file, each a list of its cells, after the byte order mark.
fn rows(csv: &str) -> Vec<Vec<String>> {
    let csv = csv
        .strip_prefix('\u{feff}')
        .expect("the file starts with a byte order mark");
    let (mut rows, mut row, mut cell) = (Vec::new(), Vec::new(), String::new());
    let (mut quoted, mut chars) = (false, csv.chars().peekable());
    while let Some(char) = chars.next() {
        match char {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut cell)),
            '\r' if !quoted && chars.peek() == Some(&'\n') => {
                chars.next();
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            char => cell.push(char),
        }
    }
    rows
}

/// The cells of the column headed `header`, row after row.
fn column(rows: &[Vec<String>], header: &str) -> Vec<String> {
    let index = rows[0]
        .iter()
        .position(|cell| cell == header)
        .unwrap_or_else(|| panic!("the file has no {header:?} column: {:?}", rows[0]));
    rows[1..].iter().map(|row| row[index].clone()).collect()
}

/// `count` drafts by `writer`, inserted at once, without the hooks that would derive their slugs.
async fn many_posts(writer: &User, count: usize) -> laravel::Result<u64> {
    let forge = forge().await?;
    Post::factory()
        .for_(Post::user, writer)
        .count(count)
        .sequence(|post, _, index| post.slug(format!("draft-{index}")))
        .recycle(&forge)
        .insert()
        .await
}

#[laravel::test]
#[cfg_attr(
    feature = "mysql",
    ignore = "InnoDB's full-text index finds committed rows alone, and each test runs in a transaction that never commits, until U49"
)]
async fn ten_thousand_posts_stream_in_the_scope_search_and_filters_of_the_list(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let ann = staff(Role::Author).await?;
    let bob = staff(Role::Author).await?;
    many_posts(&ann, 9_998).await?;
    let notes = create!(Post::factory().published() { user: &ann, title: "Zyzzyva release notes" })
        .recycle(&forge)
        .await?;
    let pitch = draft(&ann, "Zyzzyva pitch").await?;
    draft(&bob, "Zyzzyva elsewhere").await?;
    let queue = queue::fake();

    // An author's export holds their own posts alone, as their list does: the resource's query scope.
    let export = app
        .halogen()
        .tenant(&forge)
        .export::<PostResource>()
        .acting_as_past_challenge(&ann)
        .follow_redirects()
        .await;
    export
        .assert_ok()
        .assert_download("posts.csv")
        .assert_header("content-type", "text/csv; charset=utf-8");
    let all = rows(&export.text());
    assert_eq!(all.len(), 1 + 10_000);
    assert!(!column(&all, "Title").contains(&"Zyzzyva elsewhere".to_owned()));
    assert!(column(&all, "Stage").is_sorted(), "the list's order, by stage first");

    // The list's search and sort, and its filters with them.
    let searched = rows(
        &app.halogen()
            .tenant(&forge)
            .search("zyzzyva")
            .sort(Post::stage, SortDirection::Asc)
            // The list hides the ID at first, so the export's dialog checks it.
            .export_with::<PostResource>(ExportChoice::new().columns(["id"]))
            .acting_as_past_challenge(&ann)
            .follow_redirects()
            .await
            .assert_ok()
            .text(),
    );
    // By stage: the draft pitch before the published notes.
    assert_eq!(column(&searched, "ID"), [pitch.id.to_string(), notes.id.to_string()]);
    let published = app
        .halogen()
        .tenant(&forge)
        .search("zyzzyva")
        .filter(Post::published, true)
        .export_rows::<PostResource>(&ann)
        .await?;
    assert_eq!(column(&published, "Title"), ["Zyzzyva release notes"]);

    // The rows were read and sent during the request: nothing waits on a queue worker.
    queue.assert_nothing_pushed();
    Ok(())
}

// Statistics that count no post, as an emptied table's, lead PostgreSQL to plan for one post however many there are:
// nested loops that would run the search's union or its scores again for each post of the list, and parse its keys
// again for each post that a filter compares, ten thousand times over ten thousand rows. The search finds the posts
// through the index and through their writer's name, more of them than it matches beside the index, so the list
// matches its keys.
#[cfg(feature = "postgres")]
#[laravel::test]
async fn a_search_reads_the_posts_it_finds_once_whatever_postgresql_plans(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let wes = create!(User::factory().has(User::publications, &forge).author() { name: "Wes Zyzzyva" }).await?;
    // A post written and deleted leaves the table a page with no post on it, all that ANALYZE counts.
    draft(&wes, "Withdrawn").await?;
    Post::query().delete().await?;
    laravel::db::query!("ANALYZE posts").statement().await?;
    many_posts(&wes, 9_998).await?;
    create!(Post::factory().published() { user: &wes, title: "Zyzzyva release notes" })
        .recycle(&forge)
        .await?;
    draft(&wes, "Zyzzyva pitch").await?;
    // A search that repeats its work for each post fails here rather than holding the run.
    laravel::db::query!(
        "SET LOCAL enable_hashjoin = off; SET LOCAL enable_mergejoin = off; SET LOCAL statement_timeout = '10s'"
    )
    .unprepared()
    .await?;

    app.halogen()
        .tenant(&forge)
        .search("zyzzyva")
        .index::<PostResource>()
        .acting_as_past_challenge(&wes)
        .await
        .assert_halogen()
        .assert_count_table_records(10_000);
    let exported = app
        .halogen()
        .tenant(&forge)
        .search("zyzzyva")
        .export_rows::<PostResource>(&wes)
        .await?;
    assert_eq!(column(&exported, "Title").len(), 10_000);
    Ok(())
}

#[laravel::test]
async fn an_export_pages_through_ties_and_drafts_in_the_lists_order(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let ann = create!(User::factory().has(User::publications, &forge).author() { name: "Ann" }).await?;
    let bob = create!(User::factory().has(User::publications, &forge).author() { name: "Bob" }).await?;
    // More than two of the export's pages: posts published on one of three days, which tie across
    // the pages, and drafts without a publication date, by two writers, whom the Author column sorts.
    let now = Timestamp::now();
    for (writer, count) in [(&bob, 700), (&ann, 500)] {
        let id = writer.id;
        Post::factory()
            .for_(Post::user, writer)
            .count(count)
            .sequence(move |post, _, index| {
                let post = post.slug(format!("{id}-{index}"));
                match index % 4 {
                    0 => post,
                    day => post.published(true).published_at(now - (24 * day as i64).hours()),
                }
            })
            .recycle(&forge)
            .insert()
            .await?;
    }
    let posts = Post::query().get().await?;
    // One query reads the keys in the list's order, and the pages load by key.
    let sorts = Queries::matching(|sql| names(sql, "posts") && sql.contains("order by"));
    let export = async |list: TestPanel<'_, User, Of<Post>>| -> laravel::Result<Vec<String>> {
        let ids = ExportChoice::new().columns(["id"]);
        Ok(column(
            &list.export_rows_with::<PostResource>(&editor, ids).await?,
            "ID",
        ))
    };
    let ids = |posts: Vec<&Post>| -> Vec<String> { posts.iter().map(|post| post.id.to_string()).collect() };

    // The newest first and the drafts last, as the list shows them, and the posts of a day by key.
    let mut newest: Vec<&Post> = posts.iter().collect();
    newest.sort_by_key(|post| {
        (
            post.published_at.is_none(),
            std::cmp::Reverse((post.published_at, post.id)),
        )
    });
    let latest = app
        .halogen()
        .tenant(&forge)
        .sort(Post::published_at, SortDirection::Desc);
    assert_eq!(export(latest).await?, ids(newest));
    let mut by_author: Vec<&Post> = posts.iter().collect();
    by_author.sort_by_key(|post| (post.user_id != ann.id, post.id));
    let authors = app
        .halogen()
        .tenant(&forge)
        .sort_relationship(Post::user, User::name, SortDirection::Asc);
    assert_eq!(export(authors).await?, ids(by_author));
    assert_eq!(sorts.count(), 2, "an export sorts the posts once");
    Ok(())
}

#[laravel::test]
async fn an_export_writes_the_columns_that_the_user_sees_as_the_list_shows_them(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let admin = staff(Role::Admin).await?;
    let writer = create!(User::factory().has(User::publications, &forge).author() { name: "Ann Writer" }).await?;
    let syndicated = create!(Post::factory() {
        user: &writer,
        title: "Rust, again",
        stage: Stage::InReview,
        reading_time: Some(12),
        fee: Some(1_500_000),
        canonical_url: Some("https://elsewhere.example/rust".to_owned()),
    })
    .recycle(&forge)
    .await?;
    pending_comment(&syndicated).await?;
    pending_comment(&syndicated).await?;

    let editors = rows(
        &app.halogen()
            .tenant(&forge)
            .export::<PostResource>()
            .acting_as_past_challenge(&editor)
            .follow_redirects()
            .await
            .assert_ok()
            .text(),
    );
    // The columns that the list shows before the user picks others, then the export's own.
    assert_eq!(
        editors[0],
        [
            "Title",
            "Stage",
            "Author",
            "Category",
            "Published",
            "Published at",
            "Comments",
            "Original URL",
            "Tags",
        ]
    );
    let row = &editors[1];
    assert_eq!(row[..5], ["Rust, again", "In review", "Ann Writer", "", "false"]);
    assert_eq!(row[6], "2");
    assert_eq!(row[7], "https://elsewhere.example/rust");

    // Only admins see pay, in the list and in its export, once they check the fee that the list hides
    // at first. The amount stays a number, and the header names its currency.
    let admins = rows(
        &app.halogen()
            .tenant(&forge)
            .export_with::<PostResource>(ExportChoice::new().columns(["title", "fee"]))
            .acting_as_past_challenge(&admin)
            .follow_redirects()
            .await
            .assert_ok()
            .text(),
    );
    assert_eq!(column(&admins, "Fee (VND)"), ["1500000"]);
    Ok(())
}

#[laravel::test]
async fn a_vietnamese_admins_export_keeps_the_fee_a_number(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let minh = create!(User::factory().has(User::publications, &forge).admin() { locale: "vi" }).await?;
    create!(Post::factory() { fee: Some(2_500_000) })
        .recycle(&forge)
        .await?;

    // The list writes the fee as "2.500.000 ₫" for Minh, once he shows it, and the file as the number,
    // which a spreadsheet shows in its own locale, under the column's Vietnamese name.
    let file = rows(
        &app.halogen()
            .tenant(&forge)
            .export_with::<PostResource>(ExportChoice::new().columns(["fee"]))
            .acting_as_past_challenge(&minh)
            .follow_redirects()
            .await
            .assert_ok()
            .text(),
    );
    assert_eq!(column(&file, "Nhuận bút (VND)"), ["2500000"]);
    Ok(())
}

#[laravel::test]
async fn a_partner_picks_the_columns_of_their_file_with_the_author_tags_and_comment_count(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = create!(User::factory().has(User::publications, &forge).author() { name: "Ann Writer" }).await?;
    let post = create!(Post::factory() { user: &writer, title: "Rust, again", reading_time: Some(12) })
        .recycle(&forge)
        .await?;
    let mut tags = Vec::new();
    for (name, handle) in [("Rust", "rust"), ("Web", "web")] {
        tags.push(
            create!(Tag {
                publication: &forge,
                name: name,
                handle: handle
            })
            .await?
            .id,
        );
    }
    post.tags().attach(tags).await?;
    pending_comment(&post).await?;

    let choice = ExportChoice::new().columns(["comments_count", "title", "user__name", "tags__name", "reading_time"]);
    let file = rows(
        &app.halogen()
            .tenant(&forge)
            .export_with::<PostResource>(choice)
            .acting_as_past_challenge(&editor)
            .follow_redirects()
            .await
            .assert_ok()
            .text(),
    );
    // The file keeps the list's order of its columns, whatever order the partner checked them in.
    assert_eq!(
        file,
        [
            ["Title", "Author", "Reading time", "Comments", "Tags"],
            ["Rust, again", "Ann Writer", "12", "1", "Rust; Web"]
        ]
    );

    let unknown = ExportChoice::new().columns(["title", "secret"]);
    app.halogen()
        .tenant(&forge)
        .export_with::<PostResource>(unknown)
        .acting_as_past_challenge(&editor)
        .await
        .assert_unprocessable()
        .assert_json_path("errors.columns.0", "The export has no column secret.");
    let none = ExportChoice::new().columns([]);
    app.halogen()
        .tenant(&forge)
        .export_with::<PostResource>(none)
        .acting_as_past_challenge(&editor)
        .await
        .assert_unprocessable()
        .assert_json_path("errors.columns.0", "Choose at least one column to export.");
    Ok(())
}

#[laravel::test]
async fn an_export_writes_times_in_the_exporters_zone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let hanoi = staff(Role::Editor).await?;
    let berlin =
        create!(User::factory().has(User::publications, &forge).editor() { timezone: Some("Europe/Berlin") }).await?;
    let published: Timestamp = "2026-03-04T20:00:00Z".parse()?;
    create!(Post::factory().published() { user: &hanoi, title: "Rust, late", published_at: published })
        .recycle(&forge)
        .await?;

    for (editor, shown) in [
        (&hanoi, "2026-03-05T03:00:00+07:00"),
        (&berlin, "2026-03-04T21:00:00+01:00"),
    ] {
        let export = app
            .halogen()
            .tenant(&forge)
            .export::<PostResource>()
            .acting_as_past_challenge(editor)
            .follow_redirects()
            .await
            .assert_ok()
            .text();
        assert_eq!(column(&rows(&export), "Published at"), [shown]);
    }
    Ok(())
}

#[laravel::test]
async fn posts_drafted_while_the_workers_write_the_file_push_no_other_post_out_of_it(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let ann = staff(Role::Author).await?;
    many_posts(&ann, 50_001).await?;
    let queue = queue::fake();
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .sort(Post::id, SortDirection::Desc)
        .export_with::<PostResource>(ExportChoice::new().columns(["id"]))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_to("/admin/forge/posts?sort=-id");
    app.job(queue.queued_export_plan::<PostResource, _>())
        .await
        .assert_succeeded();
    let (jobs, finished) = queue.queued_export::<PostResource, _>();
    let mut jobs = jobs.into_iter();
    app.job(jobs.next().expect("the newest posts' job"))
        .await
        .assert_succeeded();
    // Newest first, the posts drafted now sort where the first job has read already: they wait for the
    // next export, and the jobs after it read the posts that the list held when the export started.
    let late = [draft(&ann, "Late one").await?.id, draft(&ann, "Late two").await?.id];
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished.clone()).then().await?;
    app.callback(finished).finally().await?;

    let link = std::sync::Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        *link.lock().unwrap() = notification.actions[0].url.clone().unwrap_or_default();
        notification.body.as_deref() == Some("50001 rows exported.")
    });
    let link = link.into_inner().unwrap();
    let file = app.get(link.as_str()).acting_as_past_challenge(&editor).await;
    let ids = column(&rows(&file.assert_ok().text()), "ID");
    assert_eq!(ids.len(), 50_001);
    let unique: std::collections::HashSet<&String> = ids.iter().collect();
    assert_eq!(unique.len(), 50_001, "no post is written twice");
    assert!(late.iter().all(|id| !unique.contains(&id.to_string())));
    Ok(())
}

#[laravel::test]
async fn posts_retitled_while_the_workers_write_the_file_are_in_it_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let ann = staff(Role::Author).await?;
    many_posts(&ann, 49_999).await?;
    let mut first = draft(&ann, "0000, the first post").await?;
    let mut last = draft(&ann, "Zzzz, the last post").await?;
    let queue = queue::fake();
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .sort(Post::title, SortDirection::Asc)
        .export_with::<PostResource>(ExportChoice::new().columns(["id"]))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_to("/admin/forge/posts?sort=title");
    app.job(queue.queued_export_plan::<PostResource, _>())
        .await
        .assert_succeeded();
    let (jobs, finished) = queue.queued_export::<PostResource, _>();
    assert_eq!(jobs.len(), 6, "a job for each 10,000 posts");
    let mut jobs = jobs.into_iter();
    app.job(jobs.next().expect("the first titles' job"))
        .await
        .assert_succeeded();
    // An editor retitles the first post to the end of the list, past the job that wrote it, and the
    // last post to its top, where that job has already been.
    first.update().title("Zzzzz, the first post retitled").await?;
    last.update().title("0001, the last post retitled").await?;
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished.clone()).then().await?;
    app.callback(finished).finally().await?;

    let link = std::sync::Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        *link.lock().unwrap() = notification.actions[0].url.clone().unwrap_or_default();
        notification.body.as_deref() == Some("50001 rows exported.")
    });
    let link = link.into_inner().unwrap();
    let file = app.get(link.as_str()).acting_as_past_challenge(&editor).await;
    let ids = column(&rows(&file.assert_ok().text()), "ID");
    let unique: std::collections::HashSet<&String> = ids.iter().collect();
    assert_eq!((ids.len(), unique.len()), (50_001, 50_001), "each post is written once");
    assert_eq!(ids.first(), Some(&first.id.to_string()), "where the list held it");
    assert_eq!(ids.last(), Some(&last.id.to_string()));
    Ok(())
}

#[laravel::test]
async fn without_database_notifications_a_list_above_the_row_cap_opens_again_with_a_toast(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let ann = staff(Role::Author).await?;
    many_posts(&ann, 50_001).await?;
    app.swap(Panel::new(any_user).tenant::<Publication>().resource::<PostResource>());
    let queue = queue::fake();

    app.halogen()
        .tenant(&forge)
        .export::<PostResource>()
        .acting_as_past_challenge(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .flash("toasts.0.title", "Too many rows to export")
        .flash(
            "toasts.0.body",
            "The list has 50001 rows, and an export holds at most 50000. Narrow it with the search or the filters.",
        )
        .flash("toasts.0.status", "danger");
    queue.assert_nothing_batched();
    Ok(())
}

/// The panel's access rule after an admin revokes a staff member's access, while their export is
/// on its way: the request passed the panel's check, and the export checks it again.
fn revoked(_: &User) -> bool {
    false
}

#[laravel::test]
async fn a_staff_member_who_loses_panel_access_gets_403_before_any_byte(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    draft(&editor, "Unsent").await?;
    app.swap(Panel::new(revoked).tenant::<Publication>().resource::<PostResource>());

    let export = app
        .halogen()
        .tenant(&forge)
        .export::<PostResource>()
        .acting_as_past_challenge(&editor)
        .follow_redirects()
        .await;
    export.assert_forbidden().assert_header_missing("content-disposition");
    assert!(!export.text().contains("Unsent"));
    Ok(())
}

#[laravel::test]
async fn an_export_starts_with_a_post_and_streams_through_a_one_time_link(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let colleague = staff(Role::Editor).await?;
    let plan = draft(&editor, "Weekly plan").await?;
    let queue = queue::fake();
    let events = event::fake();

    // A cross-site page can't start an export: a `GET` reaches no route, and a `POST` needs the token.
    app.get("/admin/forge/posts/exports")
        .acting_as_past_challenge(&editor)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_header_missing("content-disposition");
    app.halogen()
        .tenant(&forge)
        .export::<PostResource>()
        .acting_as_past_challenge(&editor)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_status(403)
        .assert_header("x-csrf-error", "token-mismatch");
    queue.assert_nothing_pushed();

    // An Inertia visit leaves the list for the link, which the browser downloads.
    let started = app
        .halogen()
        .tenant(&forge)
        .search(&plan.id.to_string())
        .export::<PostResource>()
        .acting_as_past_challenge(&editor)
        .header("x-inertia", "true")
        .await;
    started.assert_status(409);
    let link = started.header("x-inertia-location").expect("the link").to_owned();
    assert!(
        link.contains("/admin/forge/posts/exports/streams/") && link.contains("signature="),
        "{link}"
    );

    app.get(link.as_str())
        .acting_as_past_challenge(&colleague)
        .await
        .assert_not_found();
    let tampered = link.replace("signature=", "signature=0");
    app.get(tampered.as_str())
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    // Two visits at once, as a double click sends them: one downloads, the other finds the link used.
    let visit = || {
        app.get(link.as_str())
            .acting_as_past_challenge(&editor)
            .header("accept-encoding", "br, gzip")
            .into_future()
    };
    let (first, second) = task::join!(visit(), visit());
    let (file, used) = if first.status().is_success() {
        (first, second)
    } else {
        (second, first)
    };
    // The panel compresses its responses, but not a CSV, which goes out as the export reads it.
    file.assert_ok()
        .assert_download("posts.csv")
        .assert_header_missing("content-encoding");
    used.assert_not_found();
    assert_eq!(column(&rows(&file.text()), "Title"), ["Weekly plan"]);
    app.get(link.as_str())
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    assert_security_event::<ExportDownloaded>(&events, |event| {
        event.resource == "posts" && event.actor == json!(editor.id) && event.file.is_none()
    });
    events.assert_dispatched_times::<ExportDownloaded>(1);
    Ok(())
}

#[laravel::test]
async fn an_editor_starts_at_most_ten_exports_a_minute(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let version = app
        .get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();
    let export = || {
        app.halogen()
            .tenant(&forge)
            .export::<PostResource>()
            .acting_as_past_challenge(&editor)
            .from("/admin/forge/posts")
            .header("x-inertia", "true")
            .header("x-inertia-version", &version)
            .header("accept", "text/html, application/xhtml+xml")
    };
    for _ in 0..10 {
        export().await.assert_status(409);
    }
    let throttled = export().await;
    throttled.assert_status(429).assert_header_present("retry-after");
    let page = throttled.assert_halogen();
    assert_eq!(page.page().flash["toasts"][0]["title"], "Too many attempts");
    Ok(())
}
