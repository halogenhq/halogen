//! The user model of docs/users/company-login.md.

use halogen::accounts::HasSocialLogin;
use laravel::auth::social;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use users_and_access::company_login::team::User;

fn from_okta(id: &str, email: &str, groups: &[&str]) -> social::User {
    social::User {
        provider: "okta".into(),
        id: id.to_owned(),
        name: Some("Nina".to_owned()),
        nickname: None,
        email: Some(social::Email {
            address: email.to_owned(),
            verified: true,
        }),
        avatar: None,
        token: social::Token {
            access: "a-token".to_owned(),
            refresh: None,
            expires_at: None,
            scopes: Vec::new(),
        },
        raw: json!({ "groups": groups }),
    }
}

async fn comes(id: &str, email: &str) -> laravel::Result<Option<User>> {
    User::find_for_social_login(&from_okta(id, email, &["shop-staff"])).await
}

#[laravel::test]
async fn an_account_keeps_the_user_of_its_address(
    _app: Application,
) -> laravel::Result<()> {
    db::transaction(async |tx| {
        tx.schema()
            .alter("users", |table| {
                table.string("password").nullable().change();
                table.string("okta_id").nullable().unique();
            })
            .await
    })
    .await?;

    let olivia = app::models::User::factory().create().await?;
    let linked = comes("1", &olivia.email)
        .await?
        .expect("the user of the address");
    assert_eq!(linked.id, olivia.id);
    assert!(linked.password.is_some());

    let noah = create!(app::models::User::factory() {
        email_verified_at: None::<Timestamp>
    })
    .await?;
    let linked = comes("2", &noah.email)
        .await?
        .expect("the user of the address");
    assert_eq!(linked.id, noah.id);
    assert!(linked.password.is_none() && linked.email_verified_at.is_some());

    assert!(comes("3", &olivia.email).await?.is_none());
    let added = comes("3", "Nina@shop.test")
        .await?
        .expect("a user of its own");
    assert_eq!(added.email, "nina@shop.test");
    Ok(())
}
