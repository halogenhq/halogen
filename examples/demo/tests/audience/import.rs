//! The sign-up sheets of the meetups and the lists of partner newsletters, which the community team
//! imports: a reader already on the list is updated by their address, and a new one is added as an
//! import and gets the double opt-in.

use std::sync::Mutex;

use app::admin::resources::SubscriberResource;
use app::models::{Role, Subscriber, SubscriberStatus, User};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{notification, queue};

use crate::support::staff;

async fn by_email(email: &str) -> laravel::Result<Option<Subscriber>> {
    Subscriber::query().filter(Subscriber::email.eq(email)).first().await
}

#[laravel::test]
async fn a_sign_up_sheet_updates_the_readers_on_the_list_and_adds_the_others(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    create!(Subscriber::factory() {
        email: "ann@example.com",
        first_name: "Annie",
        status: SubscriberStatus::Subscribed,
        source: "website",
    })
    .await?;
    let notifications = notification::fake();
    let sheet = "Email,First name,Last name,Interests\r\n\
                 ANN@example.com,Ann,Lee,\"weekly, events\"\r\n\
                 Bob@Example.com,Bob,,releases\r\n\
                 not an address,Carl,,\r\n";

    app.halogen()
        .import::<SubscriberResource>(sheet, ImportMapping::new())
        .acting_as(&moderator)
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
    let moderator = staff(Role::Moderator).await?;
    let queue = queue::fake();
    let mut sheet = String::from("Email,First name\r\n");
    for index in 0..10_001 {
        sheet.push_str(&format!("reader{index}@example.com,Reader\r\n"));
    }

    let response = app
        .halogen()
        .import::<SubscriberResource>(&sheet, ImportMapping::new())
        .acting_as(&moderator)
        .header("accept", "application/json")
        .await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["file"][0],
        "The file has 10001 rows, and an import holds at most 10000."
    );
    queue.assert_nothing_batched();
    assert_eq!(Subscriber::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn an_import_runs_over_a_queue_batch_of_a_job_for_each_hundred_rows(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let queue = queue::fake();
    let mut sheet = String::from("Email,First name\r\n");
    for index in 0..250 {
        sheet.push_str(&format!("reader{index}@example.com,Reader\r\n"));
    }

    app.halogen()
        .import::<SubscriberResource>(&sheet, ImportMapping::new())
        .acting_as(&moderator)
        .await
        .assert_redirect();
    queue.assert_import_queued::<SubscriberResource, _>(3);
    assert_eq!(Subscriber::query().count().await?, 0, "the jobs write the rows");
    Ok(())
}

#[laravel::test]
async fn a_row_of_a_sheet_adds_a_reader_or_comes_back_with_why(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let author = staff(Role::Author).await?;
    let import = async |user: &User, email: &str| {
        let row = [("Email", email), ("First name", "Carl")];
        app.halogen()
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
    let author = staff(Role::Author).await?;

    app.halogen()
        .import::<SubscriberResource>("Email,First name\r\nann@example.com,Ann\r\n", ImportMapping::new())
        .acting_as(&author)
        .await
        .assert_forbidden();
    assert_eq!(Subscriber::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn a_member_moved_off_the_audience_cannot_reach_the_failed_rows_through_another_list(
    app: Application,
) -> laravel::Result<()> {
    let mut moderator = staff(Role::Moderator).await?;
    let notifications = notification::fake();

    app.halogen()
        .import::<SubscriberResource>("Email,First name\r\nnot an address,Carl\r\n", ImportMapping::new())
        .acting_as(&moderator)
        .await
        .assert_redirect();
    let link = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        *link.lock().unwrap() = notification.actions[0].url.clone().unwrap_or_default();
        true
    });
    let link = link.into_inner().unwrap();
    app.get(link.as_str()).acting_as(&moderator).await.assert_ok();
    // The posts list, which every member of the team may open and import into, under the import's id.
    let through_posts = link.replace("/admin/subscribers/", "/admin/posts/");
    assert_ne!(link, through_posts);
    app.get(through_posts.as_str())
        .acting_as(&moderator)
        .await
        .assert_not_found();

    // Readers' addresses are private to the community team, which an author is no longer on.
    moderator.update().role(Role::Author).await?;
    app.get(link.as_str()).acting_as(&moderator).await.assert_not_found();
    app.get(through_posts.as_str())
        .acting_as(&moderator)
        .await
        .assert_not_found();
    Ok(())
}
