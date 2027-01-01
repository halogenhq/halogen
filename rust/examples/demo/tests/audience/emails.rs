//! The email that confirms a reader's address, whose words the community team changes for each title and language.

use app::mail::ConfirmSubscription;
use app::models::{Publication, Role, Subscriber, SubscriberStatus, User};
use halogen::action::ActionName;
use halogen::testing::prelude::*;
use halogen_email_texts::SendTest;
use laravel::mail;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{anvil, forge, staff};

const BUTTON: &str = r#"<span data-type="mergeTag" data-id="confirm_button">{{ confirm_button }}</span>"#;

async fn pending(title: &Publication, email: &str, locale: &str) -> laravel::Result<Subscriber> {
    create!(Subscriber::factory() {
        email: email,
        first_name: "An",
        status: SubscriberStatus::Pending,
        locale: locale,
    })
    .recycle(title)
    .await
}

async fn save(app: &Application, editor: &User, locale: &str, subject: &str, body: &str) -> TestResponse {
    app.patch(format!("/admin/forge/confirm-subscription/{locale}"))
        .header("if-match", "0")
        .json(json!({ "subject": subject, "body": body }))
        .acting_as_past_challenge(editor)
        .await
}

#[laravel::test]
async fn a_reader_confirms_their_address_from_an_email_in_their_language(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let readers = [
        pending(&forge, "ann@example.com", "en").await?,
        pending(&forge, "an@example.com", "vi").await?,
    ];
    let outbox = mail::fake();
    app::mail::ask_to_confirm(forge.id, &readers).await?;

    for (address, subject, greeting) in [
        ("ann@example.com", "Confirm your subscription to The Forge", "Hi An,"),
        ("an@example.com", "Xác nhận đăng ký bản tin The Forge", "Chào An,"),
    ] {
        outbox.assert_queued_where::<ConfirmSubscription>(|queued| {
            queued.has_to(address)
                && queued.subject() == subject
                && queued
                    .html()
                    .is_some_and(|html| html.contains(greeting) && html.contains("signature="))
        });
    }
    Ok(())
}

#[laravel::test]
async fn the_community_team_words_the_email_for_their_title(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let moderator = staff(Role::Moderator).await?;
    save(
        &app,
        &moderator,
        "vi",
        "Chào mừng {{ first_name }}",
        &format!("<p>Một bước nữa thôi.</p><p>{BUTTON}</p>"),
    )
    .await
    .assert_redirect();

    let outbox = mail::fake();
    app::mail::ask_to_confirm(forge.id, &[pending(&forge, "an@example.com", "vi").await?]).await?;
    app::mail::ask_to_confirm(anvil.id, &[pending(&anvil, "binh@example.com", "vi").await?]).await?;
    for (address, subject) in [
        ("an@example.com", "Chào mừng An"),
        ("binh@example.com", "Xác nhận đăng ký bản tin The Anvil"),
    ] {
        outbox
            .assert_queued_where::<ConfirmSubscription>(|queued| queued.has_to(address) && queued.subject() == subject);
    }
    Ok(())
}

#[laravel::test]
async fn a_text_keeps_the_link(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    save(&app, &moderator, "en", "Welcome", "<p>Welcome aboard.</p>")
        .await
        .assert_invalid(&["body"]);
    Ok(())
}

#[laravel::test]
async fn the_team_sends_itself_a_test(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let outbox = mail::fake();
    app.post(format!(
        "/admin/forge/confirm-subscription/vi/actions/{}",
        <SendTest<User, ConfirmSubscription> as ActionName>::NAME
    ))
    .header("if-match", "*")
    .json(json!({ "address": moderator.email }))
    .acting_as_past_challenge(&moderator)
    .await
    .assert_redirect();
    outbox.assert_sent_where::<ConfirmSubscription>(|sent| {
        sent.has_to(&moderator.email) && sent.subject().ends_with("Xác nhận đăng ký bản tin The Forge")
    });
    Ok(())
}
