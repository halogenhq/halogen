//! What a colleague changes of their own way in: a second factor turned on and off, and an email
//! address changed and taken back, each an entry without the code and without the address.

use app::admin::profile::{Profile, ProfilePage};
use app::models::{ActivityEntry, User};
use halogen::testing::prelude::*;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::forge;

const PROFILE: &str = "/admin/forge/profile";
const EMAIL: &str = "/admin/multi-factor-authentication/email";

#[laravel::test]
async fn every_change_to_a_way_in_is_an_entry(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mail = mail::fake();
    let ada = create!(
        User::factory().author().without_multi_factor_authentication().has(User::publications, &forge)
            { name: "Ada", email: "ada@example.test" }
    )
    .await?;

    let sent = app
        .post(format!("{EMAIL}/codes"))
        .acting_as_past_challenge(&ada)
        .with_password_confirmed(&ada)
        .from(PROFILE)
        .await;
    sent.assert_redirect_to(PROFILE);
    let code = mail.email_authentication_code(&ada);
    app.post(EMAIL)
        .with_cookies_from(&sent)
        .acting_as_past_challenge(&ada)
        .with_password_confirmed(&ada)
        .json(json!({ "code": code }))
        .from(PROFILE)
        .await
        .assert_redirect_to(PROFILE);
    let ada = User::find_or_fail(ada.id).await?;
    app.delete(EMAIL)
        .acting_as_past_challenge(&ada)
        .with_password_confirmed(&ada)
        .from(PROFILE)
        .await
        .assert_redirect_to(PROFILE);

    let input = FormData::new()
        .set(Profile::locale, "en")
        .set(Profile::name, "Ada")
        .set(Profile::email, "new@example.test")
        .set(Profile::current_password, Some("password".to_owned()));
    app.halogen()
        .tenant(&forge)
        .submit::<ProfilePage>(input)
        .acting_as_past_challenge(&ada)
        .await
        .assert_redirect_to(PROFILE);
    let verify = mail.email_change_verification_url("new@example.test");
    let revert = mail.email_change_revert_url(&ada);
    app.get(verify.as_str())
        .acting_as_past_challenge(&ada)
        .await
        .assert_redirect_to("/admin");
    app.get(revert.as_str()).await.assert_redirect_to("/admin/login");

    for (event, kept) in [
        ("second_factor_enabled", &["factor", "ip"][..]),
        ("second_factor_disabled", &["factor", "ip"]),
        ("email_change_requested", &["ip"]),
        ("email_changed", &["ip"]),
        ("email_change_reverted", &["ip"]),
    ] {
        let entries = ActivityEntry::query()
            .filter(ActivityEntry::event.eq(event))
            .get()
            .await?;
        assert_eq!(entries.len(), 1, "{event}");
        assert_eq!(entries[0].user_id, Some(ada.id), "{event}");
        let fields: Vec<&str> = entries[0].changes.iter().map(|change| change.field.as_str()).collect();
        assert_eq!(fields, kept, "{event}");
        let text = serde_json::to_string(&entries[0].changes)?;
        assert!(
            !text.contains(&code) && !text.contains("new@example.test"),
            "{event} keeps {text}"
        );
    }
    Ok(())
}
