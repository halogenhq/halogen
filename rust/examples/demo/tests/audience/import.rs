//! The sign-up sheets of the meetups and the lists of partner newsletters, which the community team
//! imports: a reader already on the list is updated by their address, and a new one is added as an
//! import and gets the double opt-in. The organizers keep their sheets in Excel, and send a workbook
//! or the CSV file that Excel saves, with semicolons and in Windows-1252 on a European machine. A
//! sheet is imported on a durable workflow, which goes on where it was when a worker stops, and which
//! the organizer follows and can cancel among their runs.

use std::sync::Mutex;

use app::admin::resources::SubscriberResource;
use app::models::{Role, Subscriber, SubscriberStatus, User};
use halogen::import::{DurableImport, IMPORTED_ROWS_TABLE, QueuedImport};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::db::{self, Json};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{notification, queue, workflow};
use rust_xlsxwriter::Workbook;

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};

async fn by_email(email: &str) -> laravel::Result<Option<Subscriber>> {
    Subscriber::query().filter(Subscriber::email.eq(email)).first().await
}

#[laravel::test]
async fn a_sign_up_sheet_updates_the_readers_on_the_list_and_adds_the_others(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() {
        email: "ann@example.com",
        first_name: "Annie",
        status: SubscriberStatus::Subscribed,
        source: "website",
    })
    .recycle(&forge)
    .await?;
    let notifications = notification::fake();
    let sheet = "Email,First name,Last name,Interests\r\n\
                 ANN@example.com,Ann,Lee,\"weekly, events\"\r\n\
                 Bob@Example.com,Bob,,releases\r\n\
                 not an address,Carl,,\r\n";

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>(sheet, ImportMapping::new())
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();

    let ann = by_email("ann@example.com").await?.expect("Ann stays on the list");
    assert_eq!(ann.first_name, "Ann");
    assert_eq!(ann.last_name.as_deref(), Some("Lee"));
    assert_eq!(ann.interests, Json(vec!["weekly".to_owned(), "events".to_owned()]));
    assert_eq!(
        ann.status,
        SubscriberStatus::Subscribed,
        "an update leaves out what the sheet lacks"
    );
    assert_eq!(ann.source, "website", "an update keeps where the reader came from");
    let bob = by_email("bob@example.com")
        .await?
        .expect("Bob is added, his address lowercased");
    assert_eq!(bob.source, "import");
    assert_eq!(bob.status, SubscriberStatus::Pending);
    assert_eq!(
        Subscriber::query().count().await?,
        2,
        "the invalid address is not added"
    );
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.title == "Import finished"
            && notification.body.as_deref() == Some("2 rows imported. 1 row failed.")
            && notification.status == Status::Warning
    });
    Ok(())
}

#[laravel::test]
async fn a_sheet_above_the_row_cap_is_refused_before_any_row_is_written(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let queue = queue::fake();
    let mut sheet = String::from("Email,First name\r\n");
    for index in 0..10_001 {
        sheet.push_str(&format!("reader{index}@example.com,Reader\r\n"));
    }

    let response = app
        .halogen()
        .tenant(&forge)
        .import::<SubscriberResource>(&sheet, ImportMapping::new())
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["file"][0],
        "The file has more than 10000 rows, the most that an import holds."
    );
    queue.assert_nothing_batched();
    assert_eq!(Subscriber::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_sheet_that_excel_saved_with_semicolons_reads_as_the_organizers_typed_it(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() {
        email: "helene@example.com",
        first_name: "Helene",
        last_name: Some("Dubois".to_owned()),
    })
    .recycle(&forge)
    .await?;
    let notifications = notification::fake();
    // Excel on a French machine: semicolons between the cells, and Windows-1252's é and ü.
    let sheet =
        b"E-mail;First name;Last name\r\nhelene@example.com;H\xe9l\xe8ne;\r\nlukas@example.com;L\xfckas;M\xfcller\r\n";

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>(sheet, ImportMapping::new())
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();

    let helene = by_email("helene@example.com").await?.expect("Hélène stays on the list");
    assert_eq!(helene.first_name, "Hélène");
    assert_eq!(
        helene.last_name.as_deref(),
        Some("Dubois"),
        "a blank last name keeps the one on the list"
    );
    let lukas = by_email("lukas@example.com").await?.expect("Lukas is added");
    assert_eq!(
        (lukas.first_name.as_str(), lukas.last_name.as_deref()),
        ("Lükas", Some("Müller"))
    );
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.body.as_deref() == Some("2 rows imported.")
    });
    Ok(())
}

#[laravel::test]
async fn a_meetups_workbook_adds_the_readers_of_its_first_sheet(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet().set_name("Sign-ups")?;
    for (column, header) in [(0, "Email address"), (1, "First name"), (2, "Editions")] {
        sheet.write_string(0, column, header)?;
    }
    sheet.write_string(1, 0, "Mai@Example.com")?;
    sheet.write_string(1, 1, "Mai")?;
    sheet.write_string(1, 2, "events")?;
    workbook
        .add_worksheet()
        .set_name("Notes")?
        .write_string(0, 0, "Doors at 18:30")?;

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>(workbook.save_to_buffer()?, ImportMapping::new())
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();

    let mai = by_email("mai@example.com").await?.expect("Mai is added");
    assert_eq!(mai.first_name, "Mai");
    assert_eq!(mai.interests, Json(vec!["events".to_owned()]));
    assert_eq!(Subscriber::query().count().await?, 1, "the other sheet is no list");
    Ok(())
}

#[laravel::test]
async fn a_sixteen_megabyte_line_of_commas_is_refused_at_its_columns(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let queue = queue::fake();

    let response = app
        .halogen()
        .tenant(&forge)
        .import::<SubscriberResource>(",".repeat(16 << 20), ImportMapping::new())
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["file"][0],
        "A row of the file has more than 200 columns."
    );
    queue.assert_nothing_batched();
    Ok(())
}

#[laravel::test]
async fn the_example_sheet_shows_the_organizers_a_reader_in_each_column(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let author = staff(Role::Author).await?;

    let file = app
        .get("/admin/forge/subscribers/imports/example")
        .acting_as_staff(&moderator)
        .await;
    file.assert_ok()
        .assert_download("subscribers-example.csv")
        .assert_header("content-type", "text/csv; charset=utf-8");
    assert_eq!(
        file.text(),
        "\u{feff}Email,First name,Last name,Editions,Language\r\n\
         ann@example.com,Ann,Lee,\"weekly, events\",en\r\n"
    );
    // Readers' addresses are private to the community team, as their import is.
    app.get("/admin/forge/subscribers/imports/example")
        .acting_as_staff(&author)
        .await
        .assert_forbidden();
    Ok(())
}

/// A sheet of `rows` readers, from `reader0@example.com` on.
fn readers(rows: usize) -> String {
    let mut sheet = String::from("Email,First name\r\n");
    for index in 0..rows {
        sheet.push_str(&format!("reader{index}@example.com,Reader\r\n"));
    }
    sheet
}

#[laravel::test]
async fn an_import_runs_on_a_workflow_off_the_request(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let workflows = workflow::fake();

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>(&readers(250), ImportMapping::new())
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    workflows.assert_started_times::<<SubscriberResource as DurableImport>::Workflow>(1);
    assert_eq!(Subscriber::query().count().await?, 0, "the run writes the rows");
    Ok(())
}

/// An organizer follows a sheet among their runs, with the share of its readers written, and cancels
/// one sent to the wrong title before its next chunk. The run shows once more, cancelled, then leaves.
#[laravel::test]
async fn an_import_is_followed_and_cancelled_among_the_organizers_runs(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    // The queue holds the run's first batch, so the run waits.
    let _queue = queue::fake();

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>(&readers(250), ImportMapping::new())
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    let page = app
        .halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen();
    page.equals("queuedRuns.0.label", "Import Subscribers")
        .equals("queuedRuns.0.records", 250)
        .equals("queuedRuns.0.progress", 0)
        .equals("queuedRuns.0.isFinished", false)
        .equals("queuedRuns.0.isCancelled", false);
    let id = page
        .prop("queuedRuns.0.id")
        .and_then(serde_json::Value::as_str)
        .expect("the import's run")
        .to_owned();

    app.delete(format!("/admin/forge/queued-runs/{id}"))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    let runs = async || {
        app.halogen()
            .tenant(&forge)
            .index::<SubscriberResource>()
            .acting_as_staff(&moderator)
            .await
            .assert_halogen()
    };
    runs().await.equals("queuedRuns.0.isCancelled", true);
    runs().await.equals("queuedRuns", serde_json::json!([]));
    assert_eq!(
        Subscriber::query().count().await?,
        0,
        "a cancelled run writes no reader"
    );
    Ok(())
}

#[laravel::test]
async fn a_second_sheet_waits_until_the_first_has_been_imported(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let colleague = staff(Role::Moderator).await?;
    // The queue holds the first run's advance, so the run stays unfinished.
    let _queue = queue::fake();
    let import = async |user: &User| {
        app.halogen()
            .tenant(&forge)
            .import::<SubscriberResource>(&readers(3), ImportMapping::new())
            .acting_as_staff(user)
            .header("accept", "application/json")
            .await
    };

    import(&moderator).await.assert_redirect();
    let response = import(&moderator).await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["file"][0],
        "Your last import here is still running. Import this file once it has finished."
    );
    // Another member's import runs beside it.
    import(&colleague).await.assert_redirect();
    Ok(())
}

#[laravel::test]
async fn a_chunk_that_runs_again_after_its_worker_stopped_skips_the_rows_that_it_wrote(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let notifications = notification::fake();
    let resource = SubscriberResource::default();
    let importer = halogen::ResourceImports::<User>::importer(&resource).expect("the subscribers import");
    let rows = (0..150)
        .map(|index| vec![format!("reader{index}@example.com"), "Reader".to_owned()])
        .collect();
    let headers = vec!["Email".to_owned(), "First name".to_owned()];
    let mapping = vec![("email".to_owned(), 0), ("first_name".to_owned(), 1)];
    // The import was asked for under The Forge, whose readers its jobs write.
    let import = app
        .halogen::<User>()
        .tenant(&forge)
        .scope(async || QueuedImport::store("subscribers", &moderator, importer, None, headers, mapping, rows).await)
        .await?;
    // The worker stopped in the first chunk after it had written 40 rows, each recorded with its write.
    for line in 0..40_i64 {
        create!(Subscriber::factory() { email: format!("reader{line}@example.com"), first_name: "Written" })
            .recycle(&forge)
            .await?;
        db::table(IMPORTED_ROWS_TABLE)
            .insert(db::values! { import_id: import.id(), line: line })
            .await?;
    }
    let token = import.batch_token(0);

    let run = app
        .run_import_workflow::<SubscriberResource>(moderator.clone(), import.clone())
        .claim(&token)
        .with_step("dispatch batch 0", ())
        .await;
    run.assert_waiting_for(&token);
    run.resume(&token, ())
        .await
        .assert_step_ran("complete batch 0")
        .assert_completed();

    assert_eq!(Subscriber::query().count().await?, 150, "no reader is added twice");
    let written = Subscriber::query()
        .filter(Subscriber::first_name.eq("Written"))
        .count()
        .await?;
    assert_eq!(
        written, 40,
        "the rows written before the worker stopped are not written again"
    );
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.body.as_deref() == Some("150 rows imported.")
    });
    let recorded = db::table(IMPORTED_ROWS_TABLE)
        .filter(db::col("import_id").eq(import.id()))
        .count()
        .await?;
    assert_eq!(recorded, 0, "the finished import forgets its rows");
    Ok(())
}

#[laravel::test]
async fn an_import_that_stopped_when_its_moderator_left_the_audience_goes_on_once_retried(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut moderator = staff(Role::Moderator).await?;
    let notifications = notification::fake();
    let resource = SubscriberResource::default();
    let importer = halogen::ResourceImports::<User>::importer(&resource).expect("the subscribers import");
    let rows = (0..150)
        .map(|index| vec![format!("reader{index}@example.com"), "Reader".to_owned()])
        .collect();
    let headers = vec!["Email".to_owned(), "First name".to_owned()];
    let mapping = vec![("email".to_owned(), 0), ("first_name".to_owned(), 1)];
    // The import was asked for under The Forge, whose readers its jobs write.
    let import = app
        .halogen::<User>()
        .tenant(&forge)
        .scope(async || QueuedImport::store("subscribers", &moderator, importer, None, headers, mapping, rows).await)
        .await?;
    // The first chunk's job wrote 40 rows before its worker stopped, and the moderator then moved to
    // the newsroom, where nobody sees the readers.
    for line in 0..40_i64 {
        create!(Subscriber::factory() { email: format!("reader{line}@example.com"), first_name: "Written" })
            .recycle(&forge)
            .await?;
        db::table(IMPORTED_ROWS_TABLE)
            .insert(db::values! { import_id: import.id(), line: line })
            .await?;
    }
    moderator.update().role(Role::Author).await?;
    let token = import.batch_token(0);

    let run = app
        .run_import_workflow::<SubscriberResource>(moderator.clone(), import.clone())
        .claim(&token)
        .with_step("dispatch batch 0", ())
        .await;
    run.resume(&token, ()).await.assert_retrying("complete batch 0");
    app.travel(10.seconds());
    run.advance().await.assert_retrying("complete batch 0");
    app.travel(60.seconds());
    run.advance().await.assert_failed();
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.title == "Import stopped"
    });
    let recorded = async || {
        db::table(IMPORTED_ROWS_TABLE)
            .filter(db::col("import_id").eq(import.id()))
            .count()
            .await
    };
    assert_eq!(recorded().await?, 40, "the stopped import keeps the record of its rows");

    // Back on the audience team, the moderator's import resumes from the step that failed.
    moderator.update().role(Role::Moderator).await?;
    app.command(&format!("workflow:retry {}", run.id()))
        .await
        .assert_successful();
    run.advance()
        .await
        .assert_step_ran("complete batch 0")
        .assert_step_ran("forget")
        .assert_completed();
    assert_eq!(Subscriber::query().count().await?, 150, "no reader is added twice");
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.body.as_deref() == Some("150 rows imported.")
    });
    assert_eq!(recorded().await?, 0, "the finished import forgets its rows");
    Ok(())
}

#[laravel::test]
async fn a_row_of_a_sheet_adds_a_reader_or_comes_back_with_why(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let author = staff(Role::Author).await?;
    let import = async |user: &User, email: &str| {
        let row = [("Email", email), ("First name", "Carl")];
        app.halogen()
            .tenant(&forge)
            .import_row::<SubscriberResource>(user, row, ImportMapping::new())
            .await
    };

    assert_eq!(import(&moderator, "Carl@Example.com").await?, ImportOutcome::Imported);
    let carl = by_email("carl@example.com").await?.expect("Carl is added");
    assert_eq!(
        (carl.source.as_str(), carl.status),
        ("import", SubscriberStatus::Pending)
    );
    assert_eq!(
        import(&moderator, "not an address").await?,
        ImportOutcome::Failed("The email field must be a valid email address.".into())
    );
    // A writer never sees the readers, so imports none.
    let denied = import(&author, "dan@example.com")
        .await
        .expect_err("a writer imports no reader");
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    assert_eq!(Subscriber::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn writers_who_never_see_the_readers_cannot_import_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>("Email,First name\r\nann@example.com,Ann\r\n", ImportMapping::new())
        .acting_as_staff(&author)
        .await
        .assert_forbidden();
    assert_eq!(Subscriber::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_member_moved_off_the_audience_cannot_reach_the_failed_rows_through_another_list(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut moderator = staff(Role::Moderator).await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>("Email,First name\r\nnot an address,Carl\r\n", ImportMapping::new())
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    let link = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        *link.lock().unwrap() = notification.actions[0].url.clone().unwrap_or_default();
        true
    });
    let link = link.into_inner().unwrap();
    app.get(link.as_str()).acting_as_staff(&moderator).await.assert_ok();
    // The posts list, which every member of the team may open and import into, under the import's id.
    let through_posts = link.replace("/admin/forge/subscribers/", "/admin/forge/posts/");
    assert_ne!(link, through_posts);
    app.get(through_posts.as_str())
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();

    // Readers' addresses are private to the community team, which an author is no longer on.
    moderator.update().role(Role::Author).await?;
    app.get(link.as_str())
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();
    app.get(through_posts.as_str())
        .acting_as_staff(&moderator)
        .await
        .assert_not_found();
    Ok(())
}
