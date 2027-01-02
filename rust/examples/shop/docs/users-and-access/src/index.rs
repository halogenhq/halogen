//! The samples of docs/users/index.md.

pub mod configure_account_area {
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
            //#region users-and-access/index/1
            .password_reset()
            .profile::<pages::ProfilePage>()
        //#endregion users-and-access/index/1
    }
}

pub mod declare_admission_ability {
    //#region users-and-access/index/panel-access-1
    use laravel::auth::policy;

    use crate::models::{Role, User};

    /// Who may enter the panel, beside what each resource's policy lets them do there.
    pub struct AdminPolicy;

    #[policy]
    impl AdminPolicy {
        pub fn view_panel(user: &User) -> bool {
            matches!(user.role, Role::Admin | Role::Staff)
        }
    }
    //#endregion users-and-access/index/panel-access-1
}

pub mod declare_admission_ability_2 {
    //#region users-and-access/index/panel-access-2
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel).renderer::<React>()
    }
    //#endregion users-and-access/index/panel-access-2
}

pub mod return_reason_denial {
    //#region users-and-access/index/panel-access-3
    use laravel::auth::{Access, policy};

    use crate::models::User;

    pub struct AdminPolicy;

    #[policy]
    impl AdminPolicy {
        pub fn view_panel(user: &User) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin may use this panel.")
            }
        }
    }
    //#endregion users-and-access/index/panel-access-3
}

pub mod keep_development_admission_explicit {
    //#region users-and-access/index/panel-access-4
    use laravel::auth::policy;
    use laravel::config::app::Environment;

    use crate::models::User;

    pub struct AdminPolicy;

    #[policy]
    impl AdminPolicy {
        pub fn view_panel(user: &User) -> bool {
            matches!(
                laravel::config().app.env,
                Environment::Local | Environment::Testing
            ) && user.email_verified_at.is_some()
        }
    }
    //#endregion users-and-access/index/panel-access-4
}

pub mod keep_development_admission_explicit_2 {
    //#region users-and-access/index/panel-access-5
    use halogen::{Panel, any_user};
    use halogen_react::React;

    use crate::models::User;

    pub fn panel() -> Panel<User> {
        Panel::new(any_user::<User>).renderer::<React>()
    }
    //#endregion users-and-access/index/panel-access-5
}

pub mod sign_on_guard {
    //#region users-and-access/index/guard-1
    use laravel::auth::RequestGuard;
    use laravel::container::singleton;
    use laravel::prelude::*;

    use crate::models::User;

    #[singleton]
    pub struct SignOnGuard;

    impl RequestGuard for SignOnGuard {
        type User = User;

        async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
            let Some(id) = request.session()?.get::<i64>("employee") else {
                return Ok(None);
            };

            User::find(id).await
        }
    }
    //#endregion users-and-access/index/guard-1
}

pub mod use_another_guard {
    use halogen::Panel;
    use halogen_react::React;

    use super::sign_on_guard::SignOnGuard;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/index/guard-2
            .guard::<SignOnGuard>()
            .without_login()
        //#endregion users-and-access/index/guard-2
    }
}
