//! The samples of docs/users/profile.md.

pub mod write_profile_page {
    //#region users-and-access/profile/profile-page
    use halogen::form::{Form, TextInput};
    use halogen::{ActionResult, Input};
    use serde::{Deserialize, Serialize};

    use crate::models::User;
    use crate::policies::AdminPolicy;

    #[derive(Input, Serialize, Deserialize)]
    pub struct Profile {
        pub name: String,
    }

    #[halogen::page(slug = "profile", title = "Profile", policy = AdminPolicy::view_panel)]
    impl halogen::Page for ProfilePage {
        fn components(form: Form<Profile>) -> Form<Profile> {
            form.components([TextInput::new(Profile::name).required().max_length(255)])
        }

        async fn mount(user: &User) -> laravel::Result<Option<Profile>> {
            Ok(Some(Profile {
                name: user.name.clone(),
            }))
        }

        async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
            user.clone().update().name(profile.name).await?;
            Ok(ActionResult::success("Profile saved."))
        }
    }
    //#endregion users-and-access/profile/profile-page
}

pub mod register_profile_page {
    mod pages {
        pub use crate::profile::write_profile_page::ProfilePage;
    }
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/profile/profile
            .profile::<pages::ProfilePage>()
        //#endregion users-and-access/profile/profile
    }
}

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
                    .hint("Required to change your email"),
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
                halogen::accounts::require_password_confirmation::<User>().await?;
                let input = Map::from_iter([(
                    "email".to_owned(),
                    Value::from(profile.email.as_str()),
                )]);
                Rules::new()
                    .field("email", [Rule::unique(User::email).ignore(user.id)])
                    .validate(&input)
                    .await?;
                halogen::accounts::request_email_change(user, &profile.email).await?;
            }

            user.clone().update().name(profile.name).await?;
            Ok(ActionResult::success("Profile saved."))
        }
    }
    //#endregion users-and-access/profile/2
}

pub mod generate_account_page_2 {
    use halogen::Panel;
    use halogen_react::React;

    use crate::admin::pages::ProfilePage;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/profile/3
            .email_change_verification()
            .profile::<ProfilePage>()
        //#endregion users-and-access/profile/3
    }
}

pub mod delete_the_account {
    mod pages {
        pub use crate::profile::write_profile_page::ProfilePage;
    }
    //#region users-and-access/profile/delete-account-panel
    use halogen::{Panel, ability};
    use halogen_react::React;
    use laravel::auth::{Access, policy};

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
            .profile::<pages::ProfilePage>()
            .account_deletion_for(ability!(AccountPolicy::delete_own_account))
    }
    //#endregion users-and-access/profile/delete-account-panel
}

pub mod enable_flow_model_contract_2 {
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

    //#region users-and-access/profile/email-change-2
    use halogen::accounts::HasEmailChangeVerification;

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
    //#endregion users-and-access/profile/email-change-2
}

pub mod protect_action {
    //#region users-and-access/profile/password-confirmation-1
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
    use laravel::auth::Access;

    use crate::models::{Order, OrderStatus, User};

    /// Marks an open order as cancelled.
    #[derive(Action)]
    pub struct CancelOrder;

    impl Action for CancelOrder {
        type Model = Order;
        type User = User;
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition
                .icon(Icon::CircleX)
                .color(Color::Danger)
                .requires_confirmation()
                .modal_description("The order will be marked as cancelled.")
                .requires_password_confirmation()
        }

        async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(if user.is_admin() && order.status.is_open() {
                Access::allow()
            } else {
                Access::deny("Only an admin cancels an open order.")
            })
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            order.update().status(OrderStatus::Cancelled).await?;
            Ok(ActionResult::success(format!(
                "Order #{} cancelled.",
                order.number
            )))
        }
    }
    //#endregion users-and-access/profile/password-confirmation-1
}

pub mod choose_timeout {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::time::ToSpan;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/profile/password-confirmation-2
            .password_confirmation(15.minutes())
        //#endregion users-and-access/profile/password-confirmation-2
    }
}

pub mod leave_out_devices {
    mod pages {
        pub use crate::profile::write_profile_page::ProfilePage;
    }
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/profile/without-devices
            .profile::<pages::ProfilePage>()
            .without_devices()
        //#endregion users-and-access/profile/without-devices
    }
}

pub mod offer_account_deletion {
    mod pages {
        pub use crate::profile::write_profile_page::ProfilePage;
    }
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/profile/account-deletion
            .profile::<pages::ProfilePage>()
            .account_deletion()
        //#endregion users-and-access/profile/account-deletion
    }
}

pub mod hand_over_orders {
    use laravel::auth::{Authenticatable, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::model::model;

    #[model]
    #[derive(Authenticatable)]
    pub struct User {
        pub id: i64,
        pub role: Role,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
    }

    //#region users-and-access/profile/hand-over-orders
    use halogen::accounts::HasAccountDeletion;

    use crate::models::{Order, Role};

    impl HasAccountDeletion for User {
        async fn delete_account(self) -> laravel::Result<()> {
            let admin = User::query()
                .filter(User::role.eq(Role::Admin))
                .filter(User::id.ne(self.id))
                .first_or_fail()
                .await?;
            Order::query()
                .filter(Order::user_id.eq(self.id))
                .update()
                .user_id(Some(admin.id))
                .await?;

            self.delete().await
        }
    }
    //#endregion users-and-access/profile/hand-over-orders
}

pub mod check_password_in_own_code {
    //#region users-and-access/profile/own-code
    use halogen::accounts::check_current_password;

    use crate::models::{Order, OrderStatus, User};

    pub async fn cancel_order(
        order: &mut Order,
        user: &User,
        password: &str,
    ) -> laravel::Result<()> {
        check_current_password(user, password).await?;

        order.update().status(OrderStatus::Cancelled).await
    }
    //#endregion users-and-access/profile/own-code
}
