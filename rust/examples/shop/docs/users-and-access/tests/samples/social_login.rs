//! The user model of docs/users/social-login.md.

use halogen::accounts::HasSocialLogin;
use laravel::auth::social;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use users_and_access::social_login::match_returned_profile::User;

#[laravel::test]
async fn a_verified_address_replaces_the_password_of_an_unverified_user(
    _app: Application,
) -> laravel::Result<()> {
    db::transaction(async |tx| {
        tx.schema()
            .alter("users", |table| {
                table.string("password").nullable().change();
            })
            .await
    })
    .await?;
    let comes = async |email: &str| {
        let profile = social::User::fake("1").verified_email(email).into();
        User::find_for_social_login(&profile).await
    };

    let olivia = app::models::User::factory().create().await?;
    let user = comes(&olivia.email)
        .await?
        .expect("the user of the address");
    assert_eq!(user.id, olivia.id);
    assert!(user.password.is_some());

    let noah = create!(app::models::User::factory() {
        email_verified_at: None::<Timestamp>
    })
    .await?;
    let user = comes(&noah.email).await?.expect("the user of the address");
    assert_eq!(user.id, noah.id);
    assert!(user.password.is_none() && user.email_verified_at.is_some());

    let unverified = social::User::fake("1").unverified_email(&noah.email).into();
    assert!(User::find_for_social_login(&unverified).await?.is_none());
    Ok(())
}
