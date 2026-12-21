//! The samples of docs/rust/users-and-access/profile.md.

pub mod generate_account_page {
    //#region users-and-access/profile/2
    use halogen::form::{Form, TextInput};
    use halogen::json::{Map, Value};
    use halogen::{ActionResult, Input};
    use laravel::validation::{DatabaseRules, Rule, Rules};
    use serde::{Deserialize, Serialize};

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// What the profile edits of the logged-in member of the team.
    #[derive(Input, Serialize, Deserialize)]
    pub struct Profile {
        pub name: String,
        pub email: String,
        /// The current password, which a new email needs, and which the page never shows.
        #[serde(default, skip_serializing)]
        pub current_password: Option<String>,
    }

    #[halogen::page(slug = "profile", title = "Profile", policy = AdminPolicy::view_panel)]
    impl halogen::Page for ProfilePage {
        fn components(form: Form<Profile>) -> Form<Profile> {
            form.components((
                TextInput::new(Profile::name).required().max_length(255),
                TextInput::new(Profile::email)
                    .email()
                    .required()
                    .max_length(255),
                TextInput::new(Profile::current_password)
                    .label("Current password")
                    .password()
                    .current_password()
                    .hint("Needed to change your email address."),
            ))
        }

        async fn mount(user: &User) -> laravel::Result<Option<Profile>> {
            Ok(Some(Profile {
                name: user.name.clone(),
                email: user.email.clone(),
                current_password: None,
            }))
        }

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
    }
    //#endregion users-and-access/profile/2
}

pub mod generate_account_page_2 {
    //#region users-and-access/profile/3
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
    //#endregion users-and-access/profile/3
}

pub mod delete_the_account {
    //#region users-and-access/profile/delete-account-panel
    use halogen::{Panel, ability};
    use halogen_react::React;
    use laravel::auth::{Access, policy};

    use crate::admin::pages::ProfilePage;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub struct AccountPolicy;

    #[policy]
    impl AccountPolicy {
        /// The staff leave on their own, and an admin's account closes once another admin
        /// takes the catalog over.
        pub fn delete_own_account(user: &User) -> Access {
            if user.is_admin() {
                Access::deny("Ask another admin to close your account.")
            } else {
                Access::allow()
            }
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .profile::<ProfilePage>()
            .account_deletion_for(ability!(AccountPolicy::delete_own_account))
    }
    //#endregion users-and-access/profile/delete-account-panel
}
