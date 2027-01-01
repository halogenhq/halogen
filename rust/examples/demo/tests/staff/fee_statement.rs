//! A writer's fee statement of a month, which the Documents plugin (`halogen-documents`) prints, keeps and emails for the
//! admins. Spatie's fake records what would be printed. The crate's own tests cover the versions, the selections and the
//! prune.

use app::admin::documents::{FeeStatement, documents};
use app::admin::resources::StaffResource;
use app::models::{Post, Role, User};
use halogen::Status;
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen_documents::spatie_pdf::testing::{FakeDriver, PdfFake};
use halogen_documents::spatie_pdf::{PdfBuilder, PdfFactory};
use halogen_documents::testing::assert_document_kept;
use halogen_documents::{EmailDocument, EmailInput, KeptDocument, KeyInput, OpenDocument};
use halogen_react::React;
use laravel::mail::{self, Message};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::tz::TimeZone;
use laravel::time::{ToSpan, civil};

use crate::support::{forge, staff};

#[test]
fn the_documents_plugin_conforms() {
    assert_plugin_conforms::<User, React>(documents());
}

#[laravel::test]
async fn an_admin_opens_and_emails_a_writers_statement_of_a_month_as_it_was_first_made(
    app: Application,
) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let emails = mail::fake();
    let printed = PdfFake::default();
    app.swap(PdfFactory::new(PdfBuilder::new(FakeDriver).fake(&printed)));

    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let writer = create!(User::factory().has(User::publications, &forge).contributor() {
        name: "Freelancer",
        email: "freelancer@example.com",
        locale: "vi"
    })
    .await?;
    // The second came out in the last minute of the month before, in Hanoi.
    let zone = TimeZone::get("Asia/Ho_Chi_Minh")?;
    let under_way: civil::Date = laravel::now().with_time_zone(zone.clone()).date().first_of_month();
    let first = under_way.checked_sub(1.month())?;
    let midnight = first.to_zoned_datetime(zone)?.timestamp();
    let mut ownership = create!(Post::factory().published() {
        user: &writer,
        title: "<b>Ownership</b>",
        fee: 1_500_000,
        published_at: midnight + 1.minute()
    })
    .recycle(&forge)
    .await?;
    create!(Post::factory().published() {
        user: &writer,
        title: "Lifetimes",
        fee: 500_000,
        published_at: midnight - 1.minute()
    })
    .recycle(&forge)
    .await?;
    let (month, short) = (first.strftime("%Y-%m").to_string(), first.strftime("%m").to_string());
    let year = first.year();

    let panel = app.halogen().tenant(&forge);
    let list = panel.index_url::<StaffResource>();
    let open = || {
        panel
            .call_action::<StaffResource, OpenDocument<FeeStatement>>(writer.id, KeyInput { key: month.clone() })
            .from(&list)
            .follow_redirects()
    };
    open().acting_as_past_challenge(&editor).await.assert_forbidden();
    // The month under way gets no statement before it ends.
    let key = under_way.strftime("%Y-%m").to_string();
    panel
        .call_action::<StaffResource, OpenDocument<FeeStatement>>(writer.id, KeyInput { key })
        .from(&list)
        .acting_as_past_challenge(&admin)
        .await
        .assert_invalid(&["key"]);
    let page = open().acting_as_past_challenge(&admin).await.assert_halogen();
    let file = page.page().flash.get("file").expect("the file").clone();
    assert_eq!(file["viewer"], "pdf");
    assert_eq!(
        file["name"].as_str(),
        Some(format!("Bảng nhuận bút Freelancer {short}-{year}.pdf").as_str())
    );
    printed.assert_view_is("documents.fee-statement");
    printed.assert_see(&[
        format!("Bảng nhuận bút {short}/{year}").as_str(),
        "&lt;b&gt;Ownership",
        "1\u{a0}500\u{a0}000",
    ]);
    printed.assert_dont_see("Lifetimes");

    // A fee that changes later leaves the statement that the writer was sent.
    ownership.update().fee(Some(2_000_000)).await?;
    panel
        .call_action::<StaffResource, EmailDocument<FeeStatement>>(
            writer.id,
            EmailInput {
                key: month.clone(),
                to: "freelancer@example.com".to_owned(),
            },
        )
        .from(&list)
        .follow_redirects()
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The email is on its way.");
    emails.assert_queued_to::<Message>("freelancer@example.com");
    assert_eq!(KeptDocument::query().count().await?, 1);
    let statement = assert_document_kept::<FeeStatement>(&writer, &month).await;
    assert_eq!(statement.version, 1);
    assert!(statement.made_by.is_some_and(|name| name.starts_with(&admin.name)));

    app.get("/admin/forge/generated-documents")
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    app.get("/admin/forge/generated-documents")
        .acting_as_past_challenge(&admin)
        .await
        .assert_ok()
        .assert_halogen();
    Ok(())
}
