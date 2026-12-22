//! The sign-up sheets of the meetups and the lists of partner newsletters, which the community team
//! imports: a reader already on the list is updated by their address, and a new one is added as an
//! import and gets the double opt-in. The organizers keep their sheets in Excel, and send a workbook
//! or the CSV file that Excel saves, with semicolons and in Windows-1252 on a European machine. A
//! sheet is imported on a durable workflow, which goes on where it was when a worker stops, and which
//! the organizer follows and can cancel among their runs, and try again once it has stopped.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use app::admin::resources::{SubscriberImportOptions, SubscriberResource};
use app::models::{ActivityEntry, Publication, Role, Subscriber, SubscriberStatus, User};
use app::write::Write;
use halogen::import::{DurableImport, IMPORTED_ROWS_TABLE, QueuedImport};
use halogen::macro_support::ResourceCapabilities;
use halogen::testing::ImportMapping;
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::db::{self, Json};
use laravel::mail::{self, Message};
use laravel::model::create;
use laravel::storage::Disk;
use laravel::stream::TryStreamExt;
use laravel::testing::TestRun;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{broadcast, cache, notification, queue, storage, workflow};
use rust_xlsxwriter::Workbook;
use sha2::{Digest, Sha256};

use crate::support::{anvil, forge, staff};

/// The queue batch of a run's first chunks, whose dispatch the tests replace and which the queue
/// doesn't keep.
const BATCH: &str = "0198c3a0-7d6e-7c41-9a55-2f1f6f2f7a10";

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
        .acting_as_past_challenge(&moderator)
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
        bob.locale, "en",
        "a column that the sheet leaves out takes its field's default"
    );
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

/// The organizer asks the new readers of a meetup's sheet to confirm, as the website does. One on the list already gets
/// no email, and neither does anyone unless the organizer asks for it.
#[laravel::test]
async fn the_new_readers_of_a_sheet_are_asked_to_confirm_when_the_organizer_wants_it(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() { email: "ann@example.com", first_name: "Ann" })
        .recycle(&forge)
        .await?;
    let mail = mail::fake();
    let import = async |sheet: &str, mapping| {
        app.halogen()
            .tenant(&forge)
            .import::<SubscriberResource>(sheet, mapping)
            .acting_as_past_challenge(&moderator)
            .await
            .assert_redirect();
    };

    import("Email,First name\r\nbob@example.com,Bob\r\n", ImportMapping::new()).await;
    mail.assert_nothing_sent();

    let confirmed = SubscriberImportOptions {
        send_confirmation: true,
    };
    let sheet = "Email,First name\r\nann@example.com,Ann\r\nchi@example.com,Chi\r\n";
    import(sheet, ImportMapping::new().options(confirmed)).await;
    mail.assert_queued_times::<Message>(1);
    mail.assert_queued_where::<Message>(|queued| queued.has_to("chi@example.com"));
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
        .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();

    let mai = by_email("mai@example.com").await?.expect("Mai is added");
    assert_eq!(mai.first_name, "Mai");
    assert_eq!(mai.interests, Json(vec!["events".to_owned()]));
    assert_eq!(Subscriber::query().count().await?, 1, "the other sheet is no list");
    Ok(())
}

#[laravel::test]
async fn the_example_sheet_shows_the_organizers_a_reader_in_each_column(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let author = staff(Role::Author).await?;

    let file = app
        .get("/admin/forge/subscribers/imports/example")
        .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&author)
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
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    workflows.assert_started_times::<<SubscriberResource as DurableImport>::Workflow>(1);
    assert_eq!(Subscriber::query().count().await?, 0, "the run writes the rows");
    Ok(())
}

#[laravel::test]
async fn each_chunk_of_a_sheet_tells_the_open_lists_of_its_readers_in_one_event(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let broadcasts = broadcast::fake();

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>(&readers(250), ImportMapping::new())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();

    assert_eq!(Subscriber::query().count().await?, 250);
    let mut told = crate::records_told(&broadcasts);
    told.sort_unstable();
    assert_eq!(told, [50, 100, 100]);
    Ok(())
}

/// An organizer follows a sheet among their runs, with the share of its readers written, and cancels
/// one sent to the wrong title before its next chunk. The run shows once more, cancelled, then leaves.
#[laravel::test]
async fn an_import_is_followed_and_cancelled_among_the_organizers_runs(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let disk = storage::fake("local")?;
    // The queue holds the run's first batch, so the run waits.
    let _queue = queue::fake();

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>(&readers(250), ImportMapping::new())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let page = app
        .halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let runs = async || {
        app.halogen()
            .tenant(&forge)
            .index::<SubscriberResource>()
            .acting_as_past_challenge(&moderator)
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
    assert_eq!(ends().await?, [("import_cancelled".to_owned(), rows(0, 0))]);
    let files: Vec<String> = disk.all_files("halogen-files").try_collect().await?;
    assert!(files.is_empty(), "the cancelled import left {files:?}");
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
            .acting_as_past_challenge(user)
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

/// A moderator of both titles brings a meetup's sheet to each on the same evening.
#[laravel::test]
async fn a_sheet_under_way_at_one_title_holds_back_none_at_the_other(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let moderator = staff(Role::Moderator).await?;
    anvil.users().attach(&moderator).await?;
    let _queue = queue::fake();
    let import = async |title: &Publication| {
        app.halogen()
            .tenant(title)
            .import::<SubscriberResource>(&readers(3), ImportMapping::new())
            .acting_as_past_challenge(&moderator)
            .header("accept", "application/json")
            .await
    };

    import(&forge).await.assert_redirect();
    import(&anvil).await.assert_redirect();
    import(&forge).await.assert_unprocessable();
    import(&anvil).await.assert_unprocessable();
    Ok(())
}

/// Moves `moderator` to the newsroom, where nobody sees the readers, until `run` has stopped.
async fn stop(app: &Application, run: &TestRun, moderator: &mut User) -> laravel::Result<()> {
    moderator.update().role(Role::Author).await?;
    for wait in [10.seconds(), 60.seconds()] {
        run.advance().await.assert_retrying("complete batch 0");
        app.travel(wait);
    }
    run.advance().await.assert_failed();
    moderator.update().role(Role::Moderator).await?;
    Ok(())
}

/// The run of a sheet of one reader that `moderator` imported, and which waits for its first batch.
async fn started_import(
    app: &Application,
    forge: &Publication,
    moderator: &User,
) -> laravel::Result<(TestRun, QueuedImport)> {
    let user = moderator.clone();
    let resource = SubscriberResource::default();
    let importer = resource
        .imports()
        .expect("the imports")
        .importer()
        .expect("the subscribers import");
    let headers = vec!["Email".to_owned(), "First name".to_owned()];
    let mapping = vec![("email".to_owned(), 0), ("first_name".to_owned(), 1)];
    let rows = vec![vec!["mai.tran@example.com".to_owned(), "Mai".to_owned()]];
    let import = app
        .halogen::<User>()
        .tenant(forge)
        .scope(async || QueuedImport::store("subscribers", &user, importer, None, headers, mapping, rows).await)
        .await?;
    let run = app
        .run_import_workflow::<SubscriberResource>(user.clone(), import.clone())
        .claim(import.batch_token(0))
        .with_step("dispatch batch 0", BATCH)
        .await;
    Ok((run, import))
}

/// The run of such a sheet that stopped, and the path that tries it again.
async fn stopped_import(
    app: &Application,
    forge: &Publication,
    moderator: &mut User,
) -> laravel::Result<(TestRun, String)> {
    let (run, import) = started_import(app, forge, moderator).await?;
    app.travel(11.minutes());
    stop(app, &run, moderator).await?;
    Ok((run, format!("/admin/forge/subscribers/imports/retry/{}", import.id())))
}

/// The application as it runs with Reverb.
fn with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "forge"),
            ("REVERB_APP_KEY", "forge-key"),
            ("REVERB_APP_SECRET", "forge-secret"),
            ("REVERB_HOST", "ws.theforge.test"),
            ("REVERB_PORT", "443"),
            ("REVERB_SCHEME", "https"),
        ])
        .create()
}

/// The moderator's pages show the import at 100% and running until they reload once its run has ended.
#[laravel::test(app = with_reverb)]
async fn the_end_of_an_import_reloads_its_moderators_pages(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut moderator = staff(Role::Moderator).await?;
    let broadcasts = broadcast::fake();
    let told = |import: &QueuedImport| {
        let id = serde_json::json!({ "id": import.id() });
        let sent = broadcasts.broadcast_named("halogen.queued-run");
        sent.iter().filter(|sent| sent.payload == id).count()
    };

    let (run, finished) = started_import(&app, &forge, &moderator).await?;
    app.travel(11.minutes());
    run.advance().await.assert_completed();
    assert_eq!(told(&finished), 2, "the chunk's progress and the end");

    let (run, failed) = started_import(&app, &forge, &moderator).await?;
    app.travel(11.minutes());
    stop(&app, &run, &mut moderator).await?;
    assert_eq!(told(&failed), 1, "no chunk ran");
    Ok(())
}

/// The entries of the activity log that tell how the imports ended, with the rows written and refused.
async fn ends() -> laravel::Result<Vec<(String, Vec<serde_json::Value>)>> {
    let entries = ActivityEntry::query().order_by(ActivityEntry::id).get().await?;
    let ends = entries
        .into_iter()
        .filter(|entry| entry.event.starts_with("import_") && entry.event != "import_started");
    Ok(ends
        .map(|entry| {
            let rows = entry.changes.iter().map(|change| change.new.clone()).collect();
            (entry.event, rows)
        })
        .collect())
}

fn rows(written: u64, refused: u64) -> Vec<serde_json::Value> {
    vec![written.into(), refused.into()]
}

#[laravel::test]
async fn the_activity_log_tells_how_an_import_ended(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut moderator = staff(Role::Moderator).await?;
    let _notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>(
            "Email,First name\r\nan.ho@example.com,An\r\nnot an address,Bao\r\n",
            ImportMapping::new(),
        )
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    stopped_import(&app, &forge, &mut moderator).await?;
    let (run, import) = started_import(&app, &forge, &moderator).await?;
    laravel::workflow::cancel(run.id()).await?;
    import.tell_cancelled::<User>(run.id()).await?;

    assert_eq!(
        ends().await?,
        [
            ("import_finished".to_owned(), rows(1, 1)),
            ("import_failed".to_owned(), rows(0, 0)),
            ("import_cancelled".to_owned(), rows(0, 0)),
        ]
    );
    Ok(())
}

/// A moderator's sheet stopped, and the one that they imported since still runs. The first stays among their runs until
/// the second is done with, and no other sheet starts beside it once it goes on.
#[laravel::test]
async fn a_sheet_that_stopped_waits_for_the_one_imported_since(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut moderator = staff(Role::Moderator).await?;
    let _notifications = notification::fake();
    let (run, retry) = stopped_import(&app, &forge, &mut moderator).await?;
    let _queue = queue::fake();
    let import = async || {
        app.halogen()
            .tenant(&forge)
            .import::<SubscriberResource>(&readers(3), ImportMapping::new())
            .acting_as_past_challenge(&moderator)
            .header("accept", "application/json")
            .await
    };
    let try_again = async || {
        app.post(retry.as_str())
            .acting_as_past_challenge(&moderator)
            .header("accept", "application/json")
            .await
    };
    let running = serde_json::json!(["Your last import here is still running. Import this file once it has finished."]);

    import().await.assert_redirect();
    let refused = try_again().await;
    refused.assert_unprocessable();
    assert_eq!(refused.json()["errors"]["file"], running);
    let page = app
        .halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    page.equals("queuedRuns.0.isCancelled", false)
        .equals("queuedRuns.1.isCancelled", true);
    let text = |path: &str| {
        page.prop(path)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    assert!(text("queuedRuns.1.retryUrl").ends_with(&retry));

    app.delete(text("queuedRuns.0.cancelUrl"))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    try_again().await.assert_redirect();
    let refused = import().await;
    refused.assert_unprocessable();
    assert_eq!(refused.json()["errors"]["file"], running);
    run.advance().await.assert_completed();
    assert_eq!(Subscriber::query().count().await?, 1);
    Ok(())
}

/// The moderator's list loads in another tab just as they try their sheet again, and their runs go on showing it.
#[laravel::test]
async fn a_list_that_loads_as_a_sheet_is_tried_again_goes_on_following_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut moderator = staff(Role::Moderator).await?;
    let _notifications = notification::fake();
    let (run, retry) = stopped_import(&app, &forge, &mut moderator).await?;
    let _queue = queue::fake();
    app.post(retry.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    stop(&app, &run, &mut moderator).await?;
    let list = async || {
        app.halogen()
            .tenant(&forge)
            .index::<SubscriberResource>()
            .acting_as_past_challenge(&moderator)
            .await
            .assert_halogen()
    };

    // The lock that a change of the moderator's runs holds.
    let user: String = Sha256::digest(moderator.id.to_string())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let lock = cache::lock(&format!("halogen.queued-runs:{user}:lock"), 1.minute())?;
    assert!(lock.acquire().await?);
    let loaded = AtomicBool::new(false);
    let load = async {
        list().await;
        loaded.store(true, Ordering::Relaxed);
    };
    let try_again = async {
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert!(
            !loaded.load(Ordering::Relaxed),
            "the list waits for the change of the runs"
        );
        assert!(workflow::retry(run.id()).await.expect("the run is tried again"));
        lock.release().await.expect("the runs are released");
    };
    tokio::join!(load, try_again);

    list().await.equals("queuedRuns.0.isCancelled", false);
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
    let importer = resource
        .imports()
        .expect("the imports")
        .importer()
        .expect("the subscribers import");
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
        .with_step("dispatch batch 0", BATCH)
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

/// The moderator moves to the newsroom while their sheet imports, so it stops, and their batch's
/// callback comes after that. Back on the audience team, they try it again from the notification,
/// twice, and it goes on from the rows that it wrote, once.
#[laravel::test]
async fn an_import_that_stopped_when_its_moderator_left_the_audience_goes_on_from_its_notification(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut moderator = staff(Role::Moderator).await?;
    let colleague = staff(Role::Moderator).await?;
    let notifications = notification::fake();
    let resource = SubscriberResource::default();
    let importer = resource
        .imports()
        .expect("the imports")
        .importer()
        .expect("the subscribers import");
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

    // The run reads the batch itself once its callback is late, and the queue no longer keeps it.
    let run = app
        .run_import_workflow::<SubscriberResource>(moderator.clone(), import.clone())
        .claim(&token)
        .with_step("dispatch batch 0", BATCH)
        .await;
    run.assert_waiting_for(&token);
    app.travel(11.minutes());
    run.advance().await.assert_retrying("complete batch 0");
    app.travel(10.seconds());
    run.advance().await.assert_retrying("complete batch 0");
    app.travel(60.seconds());
    run.advance().await.assert_failed();
    // The batch's callback comes once the run has stopped, and leaves its files for the retry.
    import.finish_batch(run.id(), 0).await?;
    let retry = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        let Some(action) = notification.actions.first() else {
            return false;
        };
        *retry.lock().unwrap() = action.run_url.clone().unwrap_or_default();
        notification.title == "Import stopped" && action.label == "Try again" && action.close
    });
    let retry = retry.into_inner().unwrap();
    let path = format!("/admin/forge/subscribers/imports/retry/{}", import.id());
    assert!(retry.ends_with(&path), "{retry}");
    let recorded = async || {
        db::table(IMPORTED_ROWS_TABLE)
            .filter(db::col("import_id").eq(import.id()))
            .count()
            .await
    };
    assert_eq!(recorded().await?, 40, "the stopped import keeps the record of its rows");

    // An author imports no readers, and a colleague finds no import of theirs there.
    app.post(retry.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_forbidden();
    app.post(retry.as_str())
        .acting_as_past_challenge(&colleague)
        .await
        .assert_not_found();

    // Back on the audience team, the moderator tries again, twice, and the run goes on once, on the
    // queue.
    moderator.update().role(Role::Moderator).await?;
    let _queue = queue::fake();
    let try_again = async |user: &User| {
        app.post(retry.as_str())
            .acting_as_past_challenge(user)
            .from("/admin/forge/subscribers")
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Info, "Import resumed");
    };
    try_again(&moderator).await;
    try_again(&moderator).await;

    // It stops once more when they move again, and their runs offer the same retry.
    moderator.update().role(Role::Author).await?;
    for wait in [10.seconds(), 60.seconds()] {
        run.advance().await.assert_retrying("complete batch 0");
        app.travel(wait);
    }
    run.advance().await.assert_failed();
    moderator.update().role(Role::Moderator).await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    page.equals("queuedRuns.0.isCancelled", true);
    let again = page
        .prop("queuedRuns.0.retryUrl")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    assert!(again.ends_with(&path), "{again}");
    try_again(&moderator).await;
    run.advance()
        .await
        .assert_step_ran("complete batch 0")
        .assert_step_ran("forget")
        .assert_completed();
    assert_eq!(Subscriber::query().count().await?, 150, "no reader is added twice");
    let done = notifications
        .sent::<Notification>()
        .iter()
        .filter_map(|sent| sent.message::<halogen::Database>())
        .filter(|notification| notification.body.as_deref() == Some("150 rows imported."))
        .count();
    assert_eq!(done, 1);
    assert_eq!(recorded().await?, 0, "the finished import forgets its rows");

    // Once the import is done, its notification has nothing left to try.
    app.post(retry.as_str())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/subscribers")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "This import can't be resumed");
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
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let link = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        *link.lock().unwrap() = notification.actions[0].url.clone().unwrap_or_default();
        true
    });
    let link = link.into_inner().unwrap();
    app.get(link.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok();
    // The posts list, which every member of the team may open and import into, under the import's id.
    let through_posts = link.replace("/admin/forge/subscribers/", "/admin/forge/posts/");
    assert_ne!(link, through_posts);
    app.get(through_posts.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();

    // Readers' addresses are private to the community team, which an author is no longer on.
    moderator.update().role(Role::Author).await?;
    app.get(link.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();
    app.get(through_posts.as_str())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();
    Ok(())
}

/// The work files of `import` and the record of a row, written again as those of an import that started `days` ago, whose
/// ID this returns.
async fn started(disk: &Disk, import: &QueuedImport, days: i64, is_lowercase: bool) -> laravel::Result<String> {
    let started = laravel::now().timestamp() - (24 * days).hours();
    let id = ulid::Ulid::from_parts(started.as_millisecond().unsigned_abs(), u128::from(is_lowercase)).to_string();
    let id = if is_lowercase { id.to_lowercase() } else { id };
    let paths: Vec<String> = disk.all_files("halogen-files").try_collect().await?;
    for path in paths.iter().filter(|path| path.contains(import.id())) {
        disk.copy(path, &path.replace(import.id(), &id)).await?;
    }
    db::table(IMPORTED_ROWS_TABLE)
        .insert(db::values! { import_id: &id, line: 0_i64 })
        .await?;
    Ok(id)
}

#[laravel::test]
async fn a_prune_forgets_the_rows_of_its_panels_old_imports_alone(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let store = async || {
        let resource = SubscriberResource::default();
        let importer = resource
            .imports()
            .expect("the imports")
            .importer()
            .expect("the subscribers import");
        let headers = vec!["Email".to_owned()];
        let rows = vec![vec!["reader@example.com".to_owned()]];
        QueuedImport::store(
            "subscribers",
            &moderator,
            importer,
            None,
            headers,
            vec![("email".to_owned(), 0)],
            rows,
        )
        .await
    };
    let sheet = app.halogen::<User>().tenant(&forge).scope(&store).await?;
    let pitches = app
        .halogen::<User>()
        .panel::<Write>()
        .tenant(&forge)
        .scope(&store)
        .await?;
    // The newsroom's panel keeps an import for two days, and the contributors' for a week.
    for is_lowercase in [true, false] {
        started(&disk, &sheet, 3, is_lowercase).await?;
    }
    let mut kept = BTreeSet::new();
    for is_lowercase in [true, false] {
        kept.insert(started(&disk, &sheet, 1, is_lowercase).await?);
        kept.insert(started(&disk, &pitches, 3, is_lowercase).await?);
    }

    app.command("halogen:prune").await.assert_successful();
    let recorded: Vec<String> = db::table(IMPORTED_ROWS_TABLE).pluck("import_id").await?;
    assert_eq!(recorded.into_iter().collect::<BTreeSet<_>>(), kept);
    for id in kept {
        let paths: Vec<String> = disk.all_files("halogen-files").try_collect().await?;
        assert!(paths.iter().any(|path| path.contains(&id)), "{id} keeps its work files");
    }
    Ok(())
}
