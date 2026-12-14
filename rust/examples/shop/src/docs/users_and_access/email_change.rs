//! The samples of docs/rust/users-and-access/email-change.md.

pub mod enable_flow_model_contract {
    //#region users-and-access/email-change/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::admin::pages::ProfilePage;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .email_change_verification()
            .profile::<ProfilePage>()
    }
    //#endregion users-and-access/email-change/1
}

pub mod enable_flow_model_contract_2 {
    //#region users-and-access/email-change/2
    use halogen::auth::HasEmailChangeVerification;
    use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::model::model;
    use laravel::time::Timestamp;

    #[model]
    #[derive(Authenticatable, MustVerifyEmail)]
    pub struct User {
        pub id: i64,
        pub name: String,
        pub email: String,
        pub email_verified_at: Option<Timestamp>,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
    }

    /// A new address replaces the old one only once its owner opens the link mailed to
    /// it.
    impl HasEmailChangeVerification for User {
        async fn change_email(&mut self, email: &str) -> laravel::Result<()> {
            self.update()
                .email(email)
                .email_verified_at(laravel::now())
                .await
        }

        async fn find_for_email_change(id: i64) -> laravel::Result<Option<Self>> {
            User::find(id).await
        }
    }
    //#endregion users-and-access/email-change/2
}

pub mod request_verification_profile {
    //#region users-and-access/email-change/3
    use halogen::ActionResult;
    use halogen::json::{Map, Value};
    use laravel::validation::{DatabaseRules, Rule, Rules};

    use crate::admin::pages::Profile;
    use crate::models::User;

    async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
        if profile.email != user.email {
            let input = Map::from_iter([
                (
                    "current_password".to_owned(),
                    Value::from(profile.current_password),
                ),
                ("email".to_owned(), Value::from(profile.email.as_str())),
            ]);
            Rules::new()
                .field("current_password", [Rule::required()])
                .field("email", [Rule::unique(User::email).ignore(user.id)])
                .validate(&input)
                .await?;
            halogen::auth::request_email_change(user, &profile.email).await?;
        }

        user.clone().update().name(profile.name).await?;
        Ok(ActionResult::success("Profile saved."))
    }
    //#endregion users-and-access/email-change/3
}
