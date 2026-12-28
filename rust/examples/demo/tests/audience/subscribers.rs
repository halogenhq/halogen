//! The subscribers: a long list that paints before its readers arrive, counts its first 10,000
//! readers, opens on the confirmed readers and unsubscribes every bounced reader but a few at once,
//! on the queue, a chunk at a time, which the editor can cancel; the double opt-in that a new reader
//! gets, the View page that support reads, and the list's charts.

use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use app::admin::actions::{EmailSelectedSubscribers, EmailSubscribersInput, RemindPendingReaders, UnsubscribeSelected};
use app::admin::resources::{PostResource, SubscriberInput, SubscriberResource};
use app::models::{DatabaseNotification, Role, Subscriber, SubscriberStatus, User};
use halogen::action::DeleteAction;
use halogen::events::{ActionRan, RecordCreated, RecordDeleted, RecordUpdated};
use halogen::table::SortDirection;
use halogen::testing::prelude::*;
use halogen::testing::{AssertableHalogenPage, SavedViewChoice};
use halogen::{Notification, NotificationAction, Status};
use laravel::db::{self, Json};
use laravel::event::Event;
use laravel::mail::{self, Message};
use laravel::model::{create, row};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::{broadcast, notification, queue, url};
use serde_json::{Value, json};

use crate::support::{forge, new_post, staff};

async fn reader(email: &str, status: SubscriberStatus) -> laravel::Result<Subscriber> {
    let forge = forge().await?;
    create!(Subscriber::factory() { email: email, status: status })
        .recycle(&forge)
        .await
}

/// The keys of the list's rows, in order.
fn keys(page: &AssertableHalogenPage) -> Vec<i64> {
    page.prop("records.data")
        .and_then(Value::as_array)
        .expect("the list's rows")
        .iter()
        .map(|row| row["id"].as_i64().expect("a key"))
        .collect()
}

#[laravel::test]
async fn the_community_team_lists_the_readers_whom_writers_never_see(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let subscribers = || app.halogen().tenant(&forge).index::<SubscriberResource>();

    subscribers()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok()
        .assert_halogen()
        .resource::<SubscriberResource>()
        .assert_table_column_exists(Subscriber::email)
        .assert_computed_column_exists("name")
        .assert_table_column_exists(Subscriber::status)
        .assert_table_filter_exists("status")
        .assert_table_filter_exists("confirmed_at")
        .assert_table_filter_exists("created_at")
        .equals("resource.table.paginationPageOptions", json!([25, 50, 100]))
        .equals("resource.table.defaultPaginationPageOption", 50)
        .equals("resource.table.toolbarActions.0.name", "export")
        .equals("resource.table.toolbarActions.1.name", "unsubscribe-selected")
        .equals("resource.table.toolbarActions.1.requiresConfirmation", true);
    for role in [Role::Author, Role::Contributor, Role::Viewer] {
        subscribers()
            .acting_as_past_challenge(&staff(role).await?)
            .await
            .assert_forbidden();
    }
    Ok(())
}

fn mailing_service_down() -> laravel::Result<()> {
    Err(io::Error::other("the mailing service is down").into())
}

fn with_listeners_that_fail() -> Application {
    app::testing::configure()
        .with_events(|events, _| {
            events.listen(async |_: Event<RecordCreated>| mailing_service_down());
            events.listen(async |_: Event<RecordUpdated>| mailing_service_down());
            events.listen(async |_: Event<RecordDeleted>| mailing_service_down());
            events.listen(async |_: Event<ActionRan>| mailing_service_down());
        })
        .create()
}

/// A reader's write starts no transaction of its own, under the resource's `database_transactions = false`, where a
/// post's starts one.
#[laravel::test]
async fn a_reader_is_written_outside_a_transaction_of_its_own(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let started = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&started);
    db::manager().before_starting_transaction(move |_, _| {
        counted.fetch_add(1, Ordering::SeqCst);
        Ok(())
    });

    app.halogen()
        .tenant(&forge)
        .store_raw::<SubscriberResource>(
            json!({ "email": "linh.tran@example.com", "first_name": "Linh", "status": "pending" }),
        )
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    assert_eq!(
        started.load(Ordering::SeqCst),
        0,
        "a reader's write starts no transaction"
    );

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(new_post(&editor, "Hello"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert!(
        started.load(Ordering::SeqCst) > 0,
        "a post's write starts its own transaction"
    );
    Ok(())
}

/// The readers' writes run in no transaction, so each is saved by the time its listeners run.
#[laravel::test(app = with_listeners_that_fail)]
async fn a_reader_whose_listeners_fail_is_saved_all_the_same(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let panel = || app.halogen().tenant(&forge);
    let input =
        |first_name: &str| json!({ "email": "mai.pham@example.com", "first_name": first_name, "status": "pending" });

    panel()
        .store_raw::<SubscriberResource>(input("Mai"))
        .acting_as_past_challenge(&admin)
        .follow_redirects()
        .await
        .assert_reported::<io::Error>()
        .assert_halogen()
        .assert_notified(Status::Success, "Subscriber created");
    let mai = Subscriber::first_where(Subscriber::email.eq("mai.pham@example.com"))
        .await?
        .expect("the reader is saved");

    panel()
        .update_raw::<SubscriberResource>(mai.id, input("Mai Anh"))
        .acting_as_past_challenge(&admin)
        .follow_redirects()
        .await
        .assert_reported::<io::Error>()
        .assert_halogen()
        .assert_notified(Status::Success, "Subscriber saved");
    assert_eq!(Subscriber::find_or_fail(mai.id).await?.first_name, "Mai Anh");

    panel()
        .call_action::<SubscriberResource, DeleteAction>(mai.id, ())
        .acting_as_past_challenge(&admin)
        .follow_redirects()
        .await
        .assert_reported::<io::Error>()
        .assert_halogen()
        .assert_notified(Status::Success, "Subscriber deleted");
    app.assert_database_missing("subscribers", json!({ "id": mai.id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn the_newsletter_desk_reads_in_how_many_languages_its_readers_read(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    for (email, locale) in [
        ("ann@example.com", "en"),
        ("bao@example.com", "vi"),
        ("chi@example.com", "vi"),
    ] {
        create!(Subscriber::factory() { email: email, locale: locale, status: SubscriberStatus::Subscribed, confirmed_at: Some(Timestamp::now()) })
            .recycle(&forge)
            .await?;
    }
    let languages = async |query: &[(&str, &str)]| {
        app.halogen()
            .tenant(&forge)
            .query(query.to_vec())
            .index::<SubscriberResource>()
            .acting_as_past_challenge(&moderator)
            .await
            .assert_halogen()
            .reload_only(&["allSummaries"])
            .await
    };

    languages(&[])
        .await
        .equals("allSummaries", json!({ "email": { "custom": { "languages": 2 } } }));
    // The query builder keeps the Vietnamese readers alone, who read in one language.
    languages(&[
        ("filter[builder][0][constraint]", "locale"),
        ("filter[builder][0][operator]", "is"),
        ("filter[builder][0][value]", "vi"),
    ])
    .await
    .equals("allSummaries", json!({ "email": { "custom": { "languages": 1 } } }));
    Ok(())
}

#[laravel::test]
async fn the_list_paints_before_its_readers_arrive(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let ann = reader("ann@example.com", SubscriberStatus::Subscribed).await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    page.equals("resource.table.lazyLoaded", true)
        .has("canCreate")
        .missing("records")
        .missing("can")
        .missing("query");
    let deferred = &page.page().metadata.deferred_props["default"];
    for prop in [
        "records",
        "can",
        "recordUrls",
        "groups",
        "query",
        "filterIndicators",
        "searchCapped",
    ] {
        assert!(
            deferred.iter().any(|name| name == prop),
            "`{prop}` loads after the page: {deferred:?}"
        );
    }

    // The page asks for them in one request right after it paints.
    page.load_table()
        .await
        .equals("query.filters.status", "subscribed")
        .assert_can_see_table_records([ann.id]);
    Ok(())
}

#[laravel::test]
async fn a_search_of_readers_is_kept_in_no_saved_view(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;

    app.halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .equals("savedViews", Value::Null);
    app.halogen()
        .tenant(&forge)
        .search("ada@example.com")
        .save_view::<SubscriberResource>(SavedViewChoice::new("Ada"))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_list_opens_on_the_confirmed_readers_who_get_the_newsletter(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let subscribed = reader("ann@example.com", SubscriberStatus::Subscribed).await?;
    let unconfirmed = create!(Subscriber::factory() {
        email: "bao@example.com",
        status: SubscriberStatus::Pending,
        confirmed_at: None::<Timestamp>,
    })
    .recycle(&forge)
    .await?;
    let gone = reader("chi@example.com", SubscriberStatus::Unsubscribed).await?;

    app.halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .load_table()
        .await
        .equals("query.filters.status", "subscribed")
        .equals("query.filters.confirmed_at", "1")
        .assert_can_see_table_records([subscribed.id])
        .assert_can_not_see_table_records([unconfirmed.id, gone.id]);

    // A list that sets its filters drops the defaults.
    app.halogen()
        .tenant(&forge)
        .filter(Subscriber::status, SubscriberStatus::Pending)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .load_table()
        .await
        .assert_can_see_table_records([unconfirmed.id])
        .assert_count_table_records(1);
    Ok(())
}

/// The list counts its first 10,000 readers and no more: past them, it knows that more follow and
/// has no last page, and a search that narrows it counts exactly.
#[laravel::test]
async fn the_list_counts_its_first_ten_thousand_readers_and_a_search_counts_exactly(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let confirmed = Timestamp::now();
    for batch in 0..11 {
        Subscriber::insert((0..1_000).map(|index| {
            row!(Subscriber {
                publication_id: forge.id,
                email: format!("reader.{batch}.{index}@example.net"),
                first_name: "Reader",
                status: SubscriberStatus::Subscribed,
                confirmed_at: confirmed,
            })
        }))
        .await?;
    }
    let queries = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&queries);
    laravel::db::listen(move |query| {
        seen.lock()
            .unwrap()
            .push(query.sql.to_lowercase().replace(['"', '`'], ""))
    });
    let counts = || -> Vec<String> {
        std::mem::take(&mut *queries.lock().unwrap())
            .into_iter()
            // The summaries' query counts the readers' languages, which the list's count isn't.
            .filter(|sql| {
                sql.starts_with("select count(") && sql.contains("subscribers") && !sql.contains(" as summary_")
            })
            .collect()
    };
    let list = |pairs: Vec<(&'static str, &'static str)>| {
        app.halogen()
            .tenant(&forge)
            .query(pairs)
            .index::<SubscriberResource>()
            .acting_as_past_challenge(&moderator)
    };

    list(vec![("per_page", "50")])
        .await
        .assert_halogen()
        .load_table()
        .await
        .equals("resource.table.countLimit", 10_000)
        .has_count("records.data", 50)
        .equals("records.total", 10_001);
    let counted = counts();
    assert_eq!(counted.len(), 1, "{counted:#?}");
    assert!(
        counted[0].contains("limit") && counted[0].contains("10001"),
        "{counted:#?}"
    );

    // A page deep in the list, which the visit from the page before it carries the total to.
    list(vec![("per_page", "50"), ("page", "210"), ("total", "10001")])
        .await
        .assert_halogen()
        .load_table()
        .await
        .has_count("records.data", 50)
        .equals("records.current_page", 210)
        .equals("records.total", 10_501);
    assert_eq!(counts(), Vec::<String>::new());

    list(vec![("per_page", "50"), ("search", "reader.3.12")])
        .await
        .assert_halogen()
        .load_table()
        .await
        .equals("records.total", 11)
        .equals("records.last_page", 1);
    Ok(())
}

/// The list's "select all" selects every reader that the filters match, and the readers deselected
/// after it stay out of the run: support keeps two bounced readers whose mail server they are
/// fixing, and unsubscribes the other bounced ones.
#[laravel::test]
async fn every_bounced_reader_but_two_is_unsubscribed_at_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let mut bounced = Vec::new();
    for email in [
        "ann@example.com",
        "bao@example.com",
        "chi@example.com",
        "dung@example.com",
    ] {
        bounced.push(reader(email, SubscriberStatus::Bounced).await?);
    }
    let subscribed = reader("em@example.com", SubscriberStatus::Subscribed).await?;
    let kept = [bounced[1].id, bounced[3].id];

    app.halogen()
        .tenant(&forge)
        .filter(Subscriber::status, SubscriberStatus::Bounced)
        .call_bulk_action_on_matching_except::<SubscriberResource, UnsubscribeSelected>(kept, ())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    let status =
        async |id: i64| -> laravel::Result<SubscriberStatus> { Ok(Subscriber::find_or_fail(id).await?.status) };
    for reader in &bounced {
        let expected = if kept.contains(&reader.id) {
            SubscriberStatus::Bounced
        } else {
            SubscriberStatus::Unsubscribed
        };
        assert_eq!(status(reader.id).await?, expected, "{}", reader.email);
    }
    assert_eq!(status(subscribed.id).await?, SubscriberStatus::Subscribed);
    Ok(())
}

/// Name sorts by the first name and the address, which every reader has, rather than by the last
/// name, which some lack, so that no reader sorts apart from the others.
#[laravel::test]
async fn the_name_sorts_by_first_name_then_address_and_is_searched(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let named = async |first: &str, last: Option<&str>, email: &str| -> laravel::Result<Subscriber> {
        create!(Subscriber::factory() { first_name: first, last_name: last, email: email })
            .recycle(&forge)
            .await
    };
    let binh = named("Binh", Some("Tran"), "binh@example.net").await?;
    let an_tran = named("An", Some("Tran"), "an.tran@example.net").await?;
    let chi = named("Chi", None, "chi@example.net").await?;
    let an_le = named("An", Some("Le"), "an.le@example.net").await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .sort_computed("name", SortDirection::Asc)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .load_table()
        .await;
    page.equals("records.data.0.name", "An Le")
        .equals("records.data.3.name", "Chi");
    assert_eq!(keys(&page), [an_le.id, an_tran.id, binh.id, chi.id]);

    app.halogen()
        .tenant(&forge)
        .search("binh")
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .load_table()
        .await
        .assert_can_see_table_records([binh.id])
        .assert_count_table_records(1);

    // The address and the name have searches of their own: "tran" names two readers and is in
    // no address.
    let search = |column: &'static str, search: &'static str| {
        app.halogen()
            .tenant(&forge)
            .query([(format!("search_columns[{column}]"), search)])
            .index::<SubscriberResource>()
            .acting_as_past_challenge(&moderator)
    };
    let page = search("name", "tran").await.assert_halogen().load_table().await;
    page.equals("query.searchColumns", json!({ "name": "tran" }))
        .assert_can_see_table_records([binh.id, an_tran.id])
        .assert_count_table_records(2);
    search("email", "tran")
        .await
        .assert_halogen()
        .load_table()
        .await
        .assert_can_see_table_records([an_tran.id])
        .assert_count_table_records(1);
    // A column without a search of its own searches nothing.
    search("status", "tran")
        .await
        .assert_halogen()
        .load_table()
        .await
        .equals("query.searchColumns", json!({}))
        .assert_count_table_records(4);
    Ok(())
}

#[laravel::test]
async fn a_reader_added_by_the_team_is_lowercased_and_asked_to_confirm(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let mail = mail::fake();
    let store = |email: &str, first_name: &str| {
        app.halogen()
            .tenant(&forge)
            .store::<SubscriberResource>(
                FormData::new()
                    .set(Subscriber::email, email)
                    .set(Subscriber::first_name, first_name),
            )
            .acting_as_past_challenge(&moderator)
    };

    // The team adds one reader after another, so the create returns to the list. The address is
    // trimmed and lowercased.
    let list = store("  Mai.Pham@Example.com ", "Mai").follow_redirects().await;
    let mai = Subscriber::first_where(Subscriber::email.eq("mai.pham@example.com"))
        .await?
        .expect("created");
    list.assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notification(
            Notification::new("Subscriber created")
                .status(halogen::Status::Success)
                .body("mai.pham@example.com")
                .actions([NotificationAction::new("View").url(url::to(
                    &app.halogen().tenant(&forge).show_url::<SubscriberResource>(mai.id),
                ))]),
        )
        // The hook's toast shows beside the create's.
        .assert_notification(
            Notification::new("Confirmation email sent")
                .markdown_body("The link in it confirms **mai.pham@example.com**.")
                .status(halogen::Status::Info)
                .color(halogen::Color::Info),
        );
    app.assert_database_has(
        "subscribers",
        json!({ "email": "mai.pham@example.com", "status": "pending", "source": "panel", "locale": "en" }),
    )
    .await;
    mail.assert_queued_where::<Message>(|queued| {
        queued.has_to("mai.pham@example.com") && queued.subject() == "Confirm your subscription to The Forge"
    });

    // The same address in other cases is the same reader.
    store("MAI.PHAM@example.com", "Mai")
        .submitted_from(&app.halogen().tenant(&forge).create_url::<SubscriberResource>())
        .await
        .assert_redirect_back_with_errors(&["email"]);
    assert_eq!(Subscriber::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn the_team_can_add_a_pending_reader_without_the_confirmation_email(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let mail = mail::fake();

    let page = app
        .halogen()
        .tenant(&forge)
        .create::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .resource::<SubscriberResource>();
    assert_eq!(
        page.form_field(SubscriberInput::send_confirmation)["default"],
        json!(true)
    );
    app.halogen()
        .tenant(&forge)
        .store::<SubscriberResource>(
            FormData::new()
                .set(Subscriber::email, "an@example.com")
                .set(Subscriber::first_name, "An")
                .set(SubscriberInput::send_confirmation, false),
        )
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    mail.assert_nothing_sent();
    app.assert_database_has("subscribers", json!({ "email": "an@example.com", "status": "pending" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn support_reads_a_reader_on_their_view_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let subscriber = create!(Subscriber::factory() {
        email: "an@example.com",
        interests: Json(vec!["weekly".to_owned(), "events".to_owned()]),
    })
    .recycle(&forge)
    .await?;

    app.halogen()
        .tenant(&forge)
        .show::<SubscriberResource>(subscriber.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("resource.infolist.components.0.name", "email")
        .equals("resource.infolist.components.0.icon", "mail")
        .equals("resource.infolist.components.1.badge", true)
        .equals("resource.infolist.components.2.bulleted", true)
        .equals("record.email", "an@example.com")
        .equals("record.status", "subscribed")
        .equals("record.editions", json!(["The Weekly Forge", "Meetups and events"]));

    app.halogen()
        .tenant(&forge)
        .show::<SubscriberResource>(subscriber.id)
        .acting_as_past_challenge(&staff(Role::Viewer).await?)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_selected_readers_are_emailed_once_as_blind_copies(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let ann = reader("ann@example.com", SubscriberStatus::Subscribed).await?;
    let bao = reader("bao@example.com", SubscriberStatus::Bounced).await?;
    let chi = reader("chi@example.com", SubscriberStatus::Subscribed).await?;
    let mail = mail::fake();
    let input = || EmailSubscribersInput {
        subject: "Your issue was delayed".into(),
        message: "The printer broke; the issue goes out on Monday.".into(),
    };

    // The email runs on the queue, which the tests run at once, and tells the editor when it's out. The
    // message is the action's own, though a selected reader is gone.
    let gone = 999_999;
    let notifications = notification::fake();
    let emailed = app
        .halogen()
        .tenant(&forge)
        .call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>([ann.id, bao.id, gone], input())
        .acting_as_past_challenge(&moderator)
        .from(&app.halogen().tenant(&forge).index_url::<SubscriberResource>())
        .follow_redirects()
        .await;
    emailed
        .assert_halogen()
        .assert_not_notified()
        .equals("queuedRuns.0.label", "Email")
        .equals("queuedRuns.0.notification.title", "Emailed 2 readers")
        .missing("queuedRuns.0.progress");
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.title == "Emailed 2 readers" && notification.status == Status::Success
    });
    mail.assert_queued_times::<Message>(1);
    mail.assert_queued_where::<Message>(|queued| {
        queued.has_to(&moderator.email)
            && queued.has_bcc("ann@example.com")
            && queued.has_bcc("bao@example.com")
            && !queued.has_bcc("chi@example.com")
            && queued.subject() == "Your issue was delayed"
    });

    // A writer may not list the readers, so their selection emails nobody.
    let writer = staff(Role::Author).await?;
    app.halogen()
        .tenant(&forge)
        .call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>([chi.id], input())
        .acting_as_past_challenge(&writer)
        .await
        .assert_forbidden();
    mail.assert_queued_times::<Message>(1);
    Ok(())
}

/// `count` subscribed readers, `reader0@example.com` on.
async fn readers(count: usize) -> laravel::Result<()> {
    for index in 0..count {
        reader(&format!("reader{index}@example.com"), SubscriberStatus::Subscribed).await?;
    }
    Ok(())
}

/// How many readers no longer receive the newsletter.
async fn unsubscribed() -> laravel::Result<u64> {
    Subscriber::query()
        .filter(Subscriber::status.eq(SubscriberStatus::Unsubscribed))
        .count()
        .await
}

/// Unsubscribing a partner's closed list selects every reader on it, more than a request can write
/// in time, so it runs on the queue: a job for each chunk of 100 readers, each of which checks the
/// policy and the action again and tells the open lists of its readers in one event, and a notification
/// that tells the editor what it did.
#[laravel::test]
async fn unsubscribing_a_whole_list_runs_on_the_queue_a_chunk_at_a_time(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    readers(250).await?;
    let queue = queue::fake();
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .filter(Subscriber::status, SubscriberStatus::Subscribed)
        .call_bulk_action_on_matching_except::<SubscriberResource, UnsubscribeSelected>(Vec::<i64>::new(), ())
        .acting_as_past_challenge(&moderator)
        .from(&app.halogen().tenant(&forge).index_url::<SubscriberResource>())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_not_notified()
        .equals("queuedRuns.0.label", "Unsubscribe")
        .equals("queuedRuns.0.records", 250)
        .equals("queuedRuns.0.progress", 0)
        .missing("queuedRuns.0.notification");
    queue.assert_action_queued::<UnsubscribeSelected>().assert_bulk_batch(3);
    assert_eq!(unsubscribed().await?, 0, "the request unsubscribes no one");

    // Support unsubscribed one of them meanwhile, so the job that reaches them skips them.
    let mut gone = Subscriber::query()
        .filter(Subscriber::email.eq("reader120@example.com"))
        .first()
        .await?
        .expect("the reader");
    gone.update().status(SubscriberStatus::Unsubscribed).await?;
    let broadcasts = broadcast::fake();
    let (jobs, finished) = queue.queued_run::<SubscriberResource, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).total_jobs(3).finally().await?;
    let finish = queue.queued_run_finish::<DatabaseNotification>();
    // The queue hands the job out again where its worker died at the end.
    for attempt in [1, 2] {
        app.job(finish.clone()).attempt(attempt).await.assert_succeeded();
    }
    notifications.assert_sent_times::<Notification>(1);

    assert_eq!(unsubscribed().await?, 250);
    assert_eq!(crate::records_told(&broadcasts), [100, 99, 50]);
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.title == "Unsubscribe: done for 249, skipped 1" && notification.status == Status::Warning
    });
    Ok(())
}

/// A moderator who leaves The Forge while their run waits on the queue takes its authority with them:
/// each job checks that they still work for the title before it writes, and unsubscribes no one.
#[laravel::test]
async fn a_queued_run_stops_once_its_member_leaves_the_title(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    readers(150).await?;
    let queue = queue::fake();

    app.halogen()
        .tenant(&forge)
        .filter(Subscriber::status, SubscriberStatus::Subscribed)
        .call_bulk_action_on_matching_except::<SubscriberResource, UnsubscribeSelected>(Vec::<i64>::new(), ())
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    forge.users().detach(&moderator).await?;

    let (jobs, _) = queue.queued_run::<SubscriberResource, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_failed();
    }
    assert_eq!(unsubscribed().await?, 0);
    Ok(())
}

/// The editor cancels a run that went to the wrong list: the jobs that hadn't started never run, and
/// the notification counts their readers as not attempted. Another member can't cancel it.
#[laravel::test]
async fn a_queued_run_is_cancelled_by_the_editor_who_started_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let colleague = staff(Role::Moderator).await?;
    readers(250).await?;
    let queue = queue::fake();
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .filter(Subscriber::status, SubscriberStatus::Subscribed)
        .call_bulk_action_on_matching_except::<SubscriberResource, UnsubscribeSelected>(Vec::<i64>::new(), ())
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
    let id = page
        .prop("queuedRuns.0.id")
        .and_then(Value::as_str)
        .expect("the run's batch")
        .to_owned();
    let cancel = format!("/admin/forge/queued-runs/{id}");
    assert!(
        page.prop("queuedRuns.0.cancelUrl")
            .and_then(Value::as_str)
            .is_some_and(|url| url.ends_with(&cancel))
    );

    app.delete(&cancel)
        .acting_as_past_challenge(&colleague)
        .await
        .assert_not_found();
    app.delete(&cancel)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .equals("queuedRuns.0.isCancelled", true)
        .missing("queuedRuns.0.cancelUrl")
        .missing("queuedRuns.0.notification");

    // The first chunk ran before the cancel.
    let (jobs, finished) = queue.queued_run::<SubscriberResource, DatabaseNotification, _>();
    app.job(jobs[0].clone()).await.assert_succeeded();
    app.callback(finished).total_jobs(3).cancelled().finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    assert_eq!(unsubscribed().await?, 100);
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.title == "Unsubscribe: done for 100, skipped 150"
            && notification
                .body
                .as_deref()
                .is_some_and(|body| body.contains("150 not attempted: the run was cancelled."))
    });
    app.halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .equals("queuedRuns.0.id", id)
        .equals(
            "queuedRuns.0.notification.title",
            "Unsubscribe: done for 100, skipped 150",
        );
    Ok(())
}

/// The readers who never confirmed their address get the link again from the list's header, on the mail queue, as
/// one job on no record. A second reminder while the first goes on is refused rather than mailing them twice, and the
/// next one starts once the first has ended.
#[laravel::test]
async fn pending_readers_are_reminded_on_the_queue_one_reminder_at_a_time(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    reader("waiting@example.com", SubscriberStatus::Pending).await?;
    reader("confirmed@example.com", SubscriberStatus::Subscribed).await?;
    let queue = queue::fake();
    let notifications = notification::fake();
    let mail = mail::fake();
    let remind = || {
        app.halogen()
            .tenant(&forge)
            .call_resource_action::<SubscriberResource, RemindPendingReaders>(())
            .acting_as_past_challenge(&moderator)
            .from(&app.halogen().tenant(&forge).index_url::<SubscriberResource>())
            .follow_redirects()
    };

    remind()
        .await
        .assert_halogen()
        .assert_not_notified()
        .equals("queuedRuns.0.label", "Remind pending readers")
        .equals("queuedRuns.0.records", 0)
        .missing("queuedRuns.0.progress");
    remind()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Remind pending readers is running already");
    queue
        .assert_action_queued::<RemindPendingReaders>()
        .assert_bulk_batch(1);
    assert_eq!(queue.batches().len(), 1, "the refused reminder queues nothing");
    mail.assert_queued_times::<Message>(0);

    let (jobs, finished) = queue.queued_run::<SubscriberResource, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    mail.assert_queued_times::<Message>(1);
    mail.assert_queued_where::<Message>(|queued| {
        queued.has_to("waiting@example.com") && queued.subject() == "Confirm your subscription to The Forge"
    });
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.title == "One pending reader was reminded" && notification.status == Status::Success
    });

    remind()
        .await
        .assert_halogen()
        .equals("queuedRuns.0.notification.title", "One pending reader was reminded")
        .equals("queuedRuns.1.label", "Remind pending readers")
        .missing("queuedRuns.1.notification");
    assert_eq!(queue.batches().len(), 2);
    Ok(())
}

/// The worker of a reminder dies before it mails anyone, so the moderator's page says that it didn't finish. The worker
/// of the next one dies as it notifies them, so it leaves their pages after five minutes.
#[laravel::test]
async fn a_reminder_that_did_not_finish_says_so(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let queue = queue::fake();
    let remind = || {
        app.halogen()
            .tenant(&forge)
            .call_resource_action::<SubscriberResource, RemindPendingReaders>(())
            .acting_as_past_challenge(&moderator)
            .from(&app.halogen().tenant(&forge).index_url::<SubscriberResource>())
            .follow_redirects()
    };
    let list = || {
        app.halogen()
            .tenant(&forge)
            .index::<SubscriberResource>()
            .acting_as_past_challenge(&moderator)
    };

    remind().await.assert_halogen();
    let (_, finished) = queue.queued_run::<SubscriberResource, DatabaseNotification, _>();
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    list()
        .await
        .assert_halogen()
        .equals(
            "queuedRuns.0.notification.title",
            "Remind pending readers didn't finish",
        )
        .equals("queuedRuns.0.notification.status", "danger")
        .equals("unreadDatabaseNotificationsCount", 1);

    app.travel(2.minutes());
    remind().await.assert_halogen();
    let batch = queue.batches()[1].id().to_string();
    drop(queue);
    let now = Timestamp::now();
    db::table("job_batches")
        .insert(db::values! {
            id: batch, name: "reminder", total_jobs: 1, pending_jobs: 0, failed_jobs: 0, options: "{}",
            created_at: now, finished_at: now,
        })
        .await?;
    list().await.assert_halogen().missing("queuedRuns.0.notification");
    app.travel(6.minutes());
    list().await.assert_halogen().equals("queuedRuns", json!([]));
    Ok(())
}

/// The panel's asset version, which a partial reload sends.
async fn version(app: &Application, user: &User) -> String {
    app.get("/admin/forge")
        .acting_as_past_challenge(user)
        .await
        .assert_inertia()
        .page()
        .version
        .clone()
}

/// Reloads the subscribers' list for the props named in `props` alone, as a widget's deferred load.
async fn reload(app: &Application, user: &User, props: &str) -> TestResponse {
    let forge = forge().await.expect("The Forge");
    let version = version(app, user).await;
    app.get(app.halogen::<User>().tenant(&forge).index_url::<SubscriberResource>())
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .header("x-inertia-partial-component", "Halogen/Resources/Index")
        .header("x-inertia-partial-data", props)
        .acting_as_past_challenge(user)
        .await
}

#[laravel::test]
async fn the_list_charts_the_audience_above_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    reader("ann@example.com", SubscriberStatus::Subscribed).await?;
    reader("bao@example.com", SubscriberStatus::Subscribed).await?;
    reader("chi@example.com", SubscriberStatus::Bounced).await?;

    app.halogen()
        .tenant(&forge)
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .equals("headerWidgets.0.name", "audience-growth")
        .equals("headerWidgets.0.component", "ChartWidget")
        .equals("headerWidgets.1.name", "subscribers-by-status")
        .missing("widget:subscribers-by-status");

    let page = reload(&app, &moderator, "widget:audience-growth,widget:subscribers-by-status")
        .await
        .assert_halogen_partial_reload();
    page.equals("widget:audience-growth.type", "area")
        .has_count("widget:audience-growth.labels", 12)
        .equals("widget:subscribers-by-status.type", "pie")
        .equals(
            "widget:subscribers-by-status.labels",
            json!(["Pending", "Subscribed", "Unsubscribed", "Bounced"]),
        )
        .equals(
            "widget:subscribers-by-status.datasets.0.data",
            json!([0.0, 2.0, 0.0, 1.0]),
        );
    Ok(())
}

#[laravel::test]
async fn the_audience_growth_goes_back_as_far_as_its_filter_picks(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    reader("ann@example.com", SubscriberStatus::Subscribed).await?;
    let growth = async |query: &str| {
        let version = version(&app, &moderator).await;
        app.get(format!(
            "{}?{query}",
            app.halogen::<User>().tenant(&forge).index_url::<SubscriberResource>()
        ))
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .header("x-inertia-partial-component", "Halogen/Resources/Index")
        .header("x-inertia-partial-data", "widget:audience-growth")
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen_partial_reload()
    };

    growth("")
        .await
        .equals("widget:audience-growth.interval", "month")
        .has_count("widget:audience-growth.labels", 12)
        .equals("widget:audience-growth.partial", true)
        .equals(
            "widget:audience-growth.filter",
            json!({
                "value": "last_year",
                "options": [
                    { "value": "last_year", "label": "Last 12 months" },
                    { "value": "yearly", "label": "By year" },
                ],
            }),
        );
    growth("audience-growth[filter]=yearly")
        .await
        .equals("widget:audience-growth.interval", "year")
        .has_count("widget:audience-growth.labels", 10)
        .equals("widget:audience-growth.filter.value", "yearly");
    // An option the filter doesn't have reads as its default.
    growth("audience-growth[filter]=forever")
        .await
        .equals("widget:audience-growth.filter.value", "last_year");
    Ok(())
}

#[laravel::test]
#[cfg_attr(
    feature = "sqlite",
    ignore = "SQLite's `like` folds the case of ASCII letters only, until U23"
)]
async fn a_readers_vietnamese_name_is_found_with_or_without_accents(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let huong = create!(Subscriber::factory() { first_name: "Hương", last_name: "Trần", email: "reader1@example.net" })
        .recycle(&forge)
        .await?;
    let duc = create!(Subscriber::factory() { first_name: "Đức", last_name: "Nguyễn", email: "reader2@example.net" })
        .recycle(&forge)
        .await?;
    create!(Subscriber::factory() { first_name: "Hung", last_name: "Le", email: "reader3@example.net" })
        .recycle(&forge)
        .await?;

    let found = |search: &'static str| {
        app.halogen()
            .tenant(&forge)
            .search(search)
            .index::<SubscriberResource>()
            .acting_as_past_challenge(&moderator)
    };
    for search in ["huong tran", "HƯƠNG", "Trần"] {
        found(search)
            .await
            .assert_halogen()
            .load_table()
            .await
            .assert_count_table_records(1)
            .assert_can_see_table_records([huong.id]);
    }
    for search in ["duc nguyen", "ĐỨC"] {
        found(search)
            .await
            .assert_halogen()
            .load_table()
            .await
            .assert_count_table_records(1)
            .assert_can_see_table_records([duc.id]);
    }
    Ok(())
}

/// A segment's rules, by position, as the query builder sends them.
fn segment(rules: Value) -> Value {
    match rules {
        Value::Array(rules) => Value::Object(
            rules
                .into_iter()
                .enumerate()
                .map(|(position, rule)| (position.to_string(), rule))
                .collect(),
        ),
        rules => rules,
    }
}

/// The readers of a sponsor's report: those whose first name starts with "an", whatever its case,
/// who are still pending or read the Vietnamese edition.
#[laravel::test]
async fn a_segment_keeps_the_readers_who_match_every_rule_and_any_of_an_or_group(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let pending = create!(Subscriber::factory() {
        first_name: "Ann",
        email: "ann@example.net",
        status: SubscriberStatus::Pending,
        confirmed_at: None::<Timestamp>,
    })
    .recycle(&forge)
    .await?;
    let vietnamese = create!(Subscriber::factory() { first_name: "ANH", email: "anh@example.net", locale: "vi" })
        .recycle(&forge)
        .await?;
    let english = create!(Subscriber::factory() { first_name: "Andy", email: "andy@example.net" })
        .recycle(&forge)
        .await?;
    let other = create!(Subscriber::factory() {
        first_name: "Bao",
        email: "bao@example.net",
        status: SubscriberStatus::Pending,
    })
    .recycle(&forge)
    .await?;

    app.halogen()
        .tenant(&forge)
        .filter_named(
            "builder",
            segment(json!([
                { "constraint": "first_name", "operator": "starts_with", "value": "an" },
                { "or": {
                    "0": { "0": { "constraint": "status", "operator": "is", "value": ["pending"] } },
                    "1": { "0": { "constraint": "locale", "operator": "is", "value": ["vi"] } },
                } },
            ])),
        )
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .load_table()
        .await
        .assert_can_see_table_records([pending.id, vietnamese.id])
        .assert_can_not_see_table_records([english.id, other.id]);

    // An inverse operator keeps the others.
    app.halogen()
        .tenant(&forge)
        .filter_named(
            "builder",
            segment(json!([{ "constraint": "first_name", "operator": "starts_with.inverse", "value": "an" }])),
        )
        .index::<SubscriberResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .load_table()
        .await
        .assert_can_see_table_records([other.id])
        .assert_count_table_records(1);
    Ok(())
}

/// A rule on a column that the builder doesn't list, such as the readers' editions, or more rules
/// than the builder takes, drops the whole segment, which then filters nothing.
#[laravel::test]
async fn a_segment_on_an_unlisted_column_or_past_100_rules_is_not_run(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let ann = create!(Subscriber::factory() { first_name: "Ann", email: "ann@example.net" })
        .recycle(&forge)
        .await?;
    let bao = create!(Subscriber::factory() { first_name: "Bao", email: "bao@example.net" })
        .recycle(&forge)
        .await?;
    let list = |rules: Value| {
        app.halogen()
            .tenant(&forge)
            .filter_named("builder", segment(rules))
            .index::<SubscriberResource>()
            .acting_as_past_challenge(&moderator)
    };
    let rule = json!({ "constraint": "first_name", "operator": "contains", "value": "ann" });

    list(json!([rule, { "constraint": "interests", "operator": "contains", "value": "weekly" }]))
        .await
        .assert_halogen()
        .load_table()
        .await
        .assert_can_see_table_records([ann.id, bao.id]);
    list(Value::Array(vec![rule.clone(); 101]))
        .await
        .assert_halogen()
        .load_table()
        .await
        .assert_can_see_table_records([ann.id, bao.id]);
    list(Value::Array(vec![rule; 100]))
        .await
        .assert_halogen()
        .load_table()
        .await
        .assert_can_see_table_records([ann.id])
        .assert_can_not_see_table_records([bao.id]);
    Ok(())
}
