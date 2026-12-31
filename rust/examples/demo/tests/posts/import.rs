//! The partners' syndicated articles, which the editors import from the spreadsheets of their feeds:
//! each is filed under its original URL, which a second import of the feed updates by, and a row the
//! form or the policy refuses comes back in a file of failed rows.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use app::admin::resources::PostResource;
use app::models::{Category, Post, PostPolicy, PostTagPolicy, Role, Stage, Tag, User};
use halogen::events::{ImportEnd, ImportEnded, ImportStarted};
use halogen::export::ExportAction;
use halogen::form::{DateTimePicker, Form, Select, TextInput, Toggle};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{IconColumn, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{ImportMapping, ImportOutcome, assert_security_event};
use halogen::{Notification, Status};
use laravel::db::DatabaseError;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::{event, notification, task};

use crate::support::{forge, staff};

// Tags as a sheet names them, where a dash stands for no handle. The Forge imports none.
#[halogen::resource(model = Tag, policy = PostTagPolicy, without_tenant_scope, user = User, slug = "sheet-tags")]
impl halogen::ResourceHooks for SheetTagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name).required(),
            TextInput::new(Tag::handle).strip_characters(["-"]).default("none"),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((TextColumn::new(Tag::name),))
    }

    fn import(action: ImportAction<Tag>) -> ImportAction<Tag> {
        action
            .columns([ImportColumn::new(Tag::name), ImportColumn::new(Tag::handle)])
            .resolve_record(Tag::handle)
            .update_only()
    }

    async fn before_save(tag: &Tag, _: &(), _: &User) -> laravel::Result<()> {
        match tag.name.as_str() {
            "Closed" => Err(laravel::Error::msg("the archive is closed")),
            "Busy" if !WAITED.swap(true, Ordering::Relaxed) => Err(DatabaseError::PoolTimedOut.into()),
            _ => Ok(()),
        }
    }
}

// Posts as an accountant's sheet has them, with fees in cents, which the magazine's dong have none of.
#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "sheet-posts")]
impl halogen::ResourceHooks for SheetPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::slug).required(),
            Select::new(Post::stage).enum_options(),
            TextInput::new(Post::fee).money("USD").minor_units(),
            DateTimePicker::new(Post::published_at),
            Toggle::new(Post::featured),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((
            TextColumn::new(Post::slug),
            TextColumn::new(Post::stage).enum_labels(),
            TextColumn::new(Post::fee).money("USD").minor_units(),
            TextColumn::new(Post::published_at).date_time(),
            IconColumn::new(Post::featured).boolean(),
        ))
    }

    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action
    }

    fn import(action: ImportAction<Post>) -> ImportAction<Post> {
        action
            .columns([
                ImportColumn::new(Post::slug),
                ImportColumn::new(Post::stage),
                ImportColumn::new(Post::fee).guess(["Fee (USD)"]),
                ImportColumn::new(Post::published_at),
                ImportColumn::new(Post::featured),
            ])
            .resolve_record(Post::slug)
            .update_only()
    }
}

static WAITED: AtomicBool = AtomicBool::new(false);

fn with_sheet_tags() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<SheetTagResource>()
                    .resource::<SheetPostResource>(),
            );
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_sheet_tags)]
async fn a_row_whose_key_is_an_empty_text_names_no_record(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let blank = create!(Tag {
        publication: &forge,
        name: "Untitled",
        handle: ""
    })
    .await?;
    let mapping = ImportMapping::new()
        .column(Tag::name, "Name")
        .column(Tag::handle, "Handle");
    let row = [("Name", "Overwritten"), ("Handle", "-")];

    let imported = app
        .halogen()
        .tenant(&forge)
        .import_row::<SheetTagResource>(&editor, row, mapping)
        .await?;

    assert_ne!(imported, ImportOutcome::Imported);
    assert_eq!(Tag::find_or_fail(blank.id).await?.name, "Untitled");
    Ok(())
}

#[laravel::test(app = with_sheet_tags)]
async fn a_row_that_the_database_or_the_application_refuses_fails_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    for (name, handle) in [
        ("Taken", "taken"),
        ("Wasm", "wasm"),
        ("Closed", "closed"),
        ("Zig", "zig"),
        ("Busy", "busy"),
    ] {
        create!(Tag {
            publication: &forge,
            name,
            handle
        })
        .await?;
    }
    let notifications = notification::fake();
    // The table refuses the name in use, and a pool that times out once has the queue try the last row again.
    let sheet = "Name,Handle\r\nTaken,wasm\r\nOpen,closed\r\nZiggy,zig\r\nIdle,busy\r\n";
    app.halogen()
        .tenant(&forge)
        .import::<SheetTagResource>(sheet, ImportMapping::new())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    let names = Tag::query().order_by(Tag::handle.asc()).pluck(Tag::name).await?;
    assert_eq!(names, ["Idle", "Closed", "Taken", "Wasm", "Ziggy"]);
    let url = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        *url.lock().unwrap() = notification.actions[0].url.clone().unwrap_or_default();
        notification.body.as_deref() == Some("2 rows imported. 2 rows failed.")
    });
    let url = url.into_inner().unwrap();
    let file = app.get(url.as_str()).acting_as_past_challenge(&editor).await;
    assert_eq!(
        file.assert_ok().text().trim_start_matches('\u{feff}'),
        "Name,Handle,Error\r\nTaken,wasm,Something went wrong with this row\r\n\
         Open,closed,Something went wrong with this row\r\n"
    );
    Ok(())
}

#[laravel::test(app = with_sheet_tags)]
async fn each_kind_of_cell_comes_back_as_the_value_that_it_went_out_from(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let published_at: Timestamp = "2026-12-07T09:05:00Z".parse().unwrap();
    let post = create!(Post::factory() {
        title: "Ledger",
        stage: Stage::Ready,
        fee: 1999,
        published_at,
        featured: true
    })
    .recycle(&forge)
    .await?;
    let written = async || -> laravel::Result<_> {
        let post = Post::find_or_fail(post.id).await?;
        Ok((post.stage, post.fee, post.published_at, post.featured))
    };
    let import = async |sheet: String| {
        app.halogen()
            .tenant(&forge)
            .import::<SheetPostResource>(&sheet, ImportMapping::new())
            .acting_as_past_challenge(&editor)
            .await
            .assert_redirect();
    };

    let rows = app
        .halogen()
        .tenant(&forge)
        .export_rows::<SheetPostResource>(&editor)
        .await?;
    assert_eq!(
        rows[1],
        ["ledger", "Ready", "19.99", "2026-12-07T09:05:00+00:00", "true"]
    );
    import("Slug,Stage,Fee,Published at,Featured\r\nledger,draft,,,No\r\n".to_owned()).await;
    assert_eq!(written().await?, (Stage::Draft, None, None, false));
    import(format!("{}\r\n{}\r\n", rows[0].join(","), rows[1].join(","))).await;
    assert_eq!(written().await?, (Stage::Ready, Some(1999), Some(published_at), true));

    // As a person writes them, on Hanoi time.
    import("Slug,Stage,Fee,Published at,Featured\r\nledger,DRAFT,20.5,2026-12-08 16:05,off\r\n".to_owned()).await;
    let published_at: Timestamp = "2026-12-08T09:05:00Z".parse().unwrap();
    assert_eq!(written().await?, (Stage::Draft, Some(2050), Some(published_at), false));
    let row = [
        ("Slug", "ledger"),
        ("Fee", "20.505"),
        ("Published at", "2026-12-09 16:05"),
    ];
    let import = async |cells: &[(&str, &str)]| {
        app.halogen()
            .tenant(&forge)
            .import_row::<SheetPostResource>(&editor, cells.iter().copied(), ImportMapping::new())
            .await
    };
    assert_eq!(
        import(&row).await?,
        ImportOutcome::Failed("\"20.505\" in the Fee column isn't an amount in USD".into())
    );
    assert_eq!(import(&[row[0], row[2]]).await?, ImportOutcome::Imported);
    assert_eq!(
        written().await?.2,
        Some("2026-12-09T09:05:00Z".parse::<Timestamp>().unwrap())
    );
    Ok(())
}

async fn syndicated(url: &str) -> laravel::Result<Vec<Post>> {
    Post::query().filter(Post::canonical_url.eq(url)).get().await
}

#[laravel::test]
async fn syndicated_posts_are_filed_under_their_original_url_which_a_second_import_updates_by(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let rust = create!(Category::factory() { name: "Rust", slug: "rust" })
        .recycle(&forge)
        .await?;
    let notifications = notification::fake();
    let events = event::fake();
    let feed = "Headline,Original URL,Teaser,Section\r\n\
                Async traits land,https://partner.example/async-traits,What changes for libraries,Rust\r\n\
                Zero-cost errors,https://partner.example/errors,,\r\n";

    // The Original URL column is the import column's label; the others are mapped in the dialog.
    app.halogen()
        .tenant(&forge)
        .import::<PostResource>(
            feed,
            ImportMapping::new()
                .column(Post::title, "Headline")
                .column(Post::excerpt, "Teaser")
                .column(Post::category_id, "Section"),
        )
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_not_notified()
        .equals("queuedRuns.0.label", "Import Posts")
        .equals("queuedRuns.0.records", 2)
        .equals("queuedRuns.0.progress", 100)
        .equals("queuedRuns.0.notification.title", "Import finished");

    // The start is on the security trail, whatever its rows become.
    assert_security_event::<ImportStarted>(&events, |event| {
        (event.resource.as_str(), event.rows) == ("posts", 2) && event.actor == json!(editor.id)
    });
    assert_security_event::<ImportEnded>(&events, |event| {
        (event.resource.as_str(), event.end) == ("posts", ImportEnd::Finished)
            && (event.written, event.refused) == (2, 0)
            && event.actor == json!(editor.id)
    });
    let [post] = <[Post; 1]>::try_from(syndicated("https://partner.example/async-traits").await?).expect("one post");
    assert_eq!(post.title, "Async traits land");
    assert_eq!(post.excerpt.as_deref(), Some("What changes for libraries"));
    assert_eq!(post.category_id, Some(rust.id));
    assert_eq!(
        post.user_id, editor.id,
        "the importer is the author, as on the create page"
    );
    assert_eq!(syndicated("https://partner.example/errors").await?[0].category_id, None);
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        notification.title == "Import finished"
            && notification.body.as_deref() == Some("2 rows imported.")
            && notification.status == Status::Success
            && notification.actions.is_empty()
    });

    let feed = "Title,Original URL\r\nAsync traits are stable,https://partner.example/async-traits\r\n";
    app.halogen()
        .tenant(&forge)
        .import::<PostResource>(feed, ImportMapping::new())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let updated = syndicated("https://partner.example/async-traits").await?;
    assert_eq!(updated.len(), 1, "the post is updated rather than filed twice");
    assert_eq!(updated[0].id, post.id);
    assert_eq!(updated[0].title, "Async traits are stable");
    assert_eq!(
        updated[0].excerpt, post.excerpt,
        "a column the file lacks keeps its value"
    );
    Ok(())
}

#[laravel::test]
async fn a_partners_section_that_the_magazine_lacks_files_the_article_under_news_until_its_licence_ends(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;
    let feed = "Title,Original URL,Category,Licence ends\r\n\
                Gardening for coders,https://partner.example/gardening,Gardening,31/12/2026\r\n\
                No licence date,https://partner.example/undated,,\r\n";

    app.halogen()
        .tenant(&forge)
        .import::<PostResource>(feed, ImportMapping::new())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    let gardening = &syndicated("https://partner.example/gardening").await?[0];
    assert_eq!(gardening.category_id, Some(news.id));
    assert_eq!(
        gardening.expires_on.map(|day| day.to_string()).as_deref(),
        Some("2026-12-31")
    );
    let undated = &syndicated("https://partner.example/undated").await?[0];
    assert_eq!(
        (undated.category_id, undated.expires_on),
        (None, None),
        "a blank section stays blank"
    );
    Ok(())
}

#[laravel::test]
async fn a_row_whose_original_url_two_posts_have_updates_neither(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let url = "https://partner.example/twice";
    for _ in 0..2 {
        create!(Post::factory() { title: "Filed twice", canonical_url: url })
            .recycle(&forge)
            .await?;
    }

    let imported = app
        .halogen()
        .tenant(&forge)
        .import_row::<PostResource>(
            &editor,
            [("Title", "Renamed"), ("Original URL", url)],
            ImportMapping::new(),
        )
        .await?;

    assert_eq!(imported, ImportOutcome::Failed("Several records match this row".into()));
    assert!(syndicated(url).await?.iter().all(|post| post.title == "Filed twice"));
    Ok(())
}

#[laravel::test]
async fn a_row_the_form_refuses_comes_back_with_why_and_the_others_are_written(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let other = staff(Role::Editor).await?;
    let notifications = notification::fake();
    let feed = "Title,Original URL,Category\r\n\
                Kept,https://partner.example/kept,\r\n\
                Broken link,not a link,\r\n\
                \"=HYPERLINK(\"\"https://evil.example\"\")\",https://partner.example/formula,Gardening\r\n";

    app.halogen()
        .tenant(&forge)
        .import::<PostResource>(feed, ImportMapping::new())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    assert_eq!(syndicated("https://partner.example/kept").await?.len(), 1);
    assert!(syndicated("not a link").await?.is_empty());
    assert!(syndicated("https://partner.example/formula").await?.is_empty());
    let failures = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&editor, |notification| {
        let action = &notification.actions[0];
        *failures.lock().unwrap() = action.url.clone().unwrap_or_default();
        notification.body.as_deref() == Some("1 row imported. 2 rows failed.")
            && notification.status == Status::Warning
            && action.label == "Download failed rows"
            && action.mark_as_read
            && action.open_url_in_new_tab
    });
    let url = failures.into_inner().unwrap();
    assert!(url.contains("/admin/forge/posts/imports/"), "{url}");

    let file = app.get(url.as_str()).acting_as_past_challenge(&editor).await;
    file.assert_ok()
        .assert_download("posts-failures.csv")
        .assert_header("content-type", "text/csv; charset=utf-8");
    let text = file.text();
    let lines: Vec<&str> = text.trim_start_matches('\u{feff}').lines().collect();
    assert_eq!(lines[0], "Title,Original URL,Category,Error");
    assert!(
        lines[1].starts_with("Broken link,not a link,,") && lines[1].contains("URL"),
        "{}",
        lines[1]
    );
    assert_eq!(
        lines[2],
        "\"'=HYPERLINK(\"\"https://evil.example\"\")\",https://partner.example/formula,Gardening,\
         \"No record matches \"\"Gardening\"\" in the Category column\"",
        "a cell that a spreadsheet would run stays text"
    );
    assert_eq!(lines.len(), 3);

    // The file is the importer's alone.
    app.get(url.as_str())
        .acting_as_past_challenge(&other)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_file_without_a_column_that_the_import_requires_is_refused(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;

    let response = app
        .halogen()
        .tenant(&forge)
        .import::<PostResource>(
            "Title,Link\r\nOrphan,https://partner.example/orphan\r\n",
            ImportMapping::new(),
        )
        .acting_as_past_challenge(&editor)
        .header("accept", "application/json")
        .await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["mapping.canonical_url"][0],
        "Choose the file's column for Original URL"
    );
    assert!(syndicated("https://partner.example/orphan").await?.is_empty());
    Ok(())
}

// A workbook cut off inside its file, which the server refuses with a `400` once it reads it.
const CUT_OFF: &str =
    "--halogen\r\nContent-Disposition: form-data; name=\"file\"; filename=\"feed.csv\"\r\n\r\nTitle,Link\r\n";

#[laravel::test]
async fn a_viewer_is_refused_before_the_import_reads_their_file(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let viewer = staff(Role::Viewer).await?;
    let import = |user: &User| {
        app.post("/admin/forge/posts/imports")
            .acting_as_past_challenge(user)
            .header("accept", "application/json")
            .header("content-type", "multipart/form-data; boundary=halogen")
            .body(CUT_OFF)
    };
    // The viewer's refusal comes before the body, which the editor's start reads and finds cut off.
    import(&viewer).await.assert_forbidden();
    import(&editor).await.assert_status(400);
    Ok(())
}

#[laravel::test]
async fn an_editor_starts_at_most_five_imports_a_minute(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let import = || {
        app.halogen()
            .tenant(&forge)
            .import::<PostResource>(
                "Title,Link\r\nOrphan,https://partner.example/orphan\r\n",
                ImportMapping::new(),
            )
            .acting_as_past_challenge(&editor)
            .header("accept", "application/json")
    };
    for _ in 0..5 {
        import().await.assert_unprocessable();
    }
    import().await.assert_status(429).assert_header_present("retry-after");
    Ok(())
}

#[laravel::test]
async fn each_row_is_written_or_refused_as_the_imports_jobs_write_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let viewer = staff(Role::Viewer).await?;
    let row = |url| [("Headline", "Async traits land"), ("Original URL", url)];
    let mapping = || ImportMapping::new().column(Post::title, "Headline");

    let imported = app
        .halogen()
        .tenant(&forge)
        .import_row::<PostResource>(&editor, row("https://partner.example/async-traits"), mapping())
        .await?;
    assert_eq!(imported, ImportOutcome::Imported);
    assert_eq!(
        syndicated("https://partner.example/async-traits").await?[0].title,
        "Async traits land"
    );

    let broken = app
        .halogen()
        .tenant(&forge)
        .import_row::<PostResource>(&editor, row("not a link"), mapping())
        .await?;
    assert_eq!(
        broken,
        ImportOutcome::Failed("The canonical URL field must be a valid URL.".into())
    );
    // A viewer writes no post, so the policy refuses their import before any row.
    let refused = app
        .halogen()
        .tenant(&forge)
        .import_row::<PostResource>(&viewer, row("https://partner.example/leaked"), mapping())
        .await;
    assert_eq!(refused.map_err(|error| error.status().as_u16()), Err(403));
    assert!(syndicated("https://partner.example/leaked").await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn two_imports_of_one_partner_feed_at_once_file_its_article_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let url = "https://partner.example/async-closures";
    let row = || [("Headline", "Async closures land"), ("Original URL", url)];
    let mapping = || ImportMapping::new().column(Post::title, "Headline");
    let (one, other) = (app.halogen().tenant(&forge), app.halogen().tenant(&forge));

    // Each row resolves the post by its original URL under the record's lock, so the second waits for
    // the first's post and updates it rather than filing a second copy.
    let (first, second) = task::join!(
        one.import_row::<PostResource>(&editor, row(), mapping()),
        other.import_row::<PostResource>(&editor, row(), mapping()),
    );

    assert_eq!(first?, ImportOutcome::Imported);
    assert_eq!(second?, ImportOutcome::Imported);
    assert_eq!(syndicated(url).await?.len(), 1);
    Ok(())
}
