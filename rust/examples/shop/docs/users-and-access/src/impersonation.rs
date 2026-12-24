//! The samples of docs/users/impersonation.md.

pub mod declare_who_can_act {
    use laravel::auth::{Authenticatable, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::model::model;

    use crate::models::Role;

    #[model]
    #[derive(Authenticatable)]
    pub struct User {
        pub id: i64,
        pub email: String,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
        pub role: Role,
    }

    //#region users-and-access/impersonation/1
    use halogen::accounts::HasImpersonation;

    impl HasImpersonation for User {
        fn can_impersonate(&self) -> bool {
            self.role == Role::Admin
        }

        async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Self>> {
            User::find(id).await
        }
    }
    //#endregion users-and-access/impersonation/1
}

pub mod protect_targets {
    use laravel::auth::{Authenticatable, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::model::model;

    use crate::models::Role;

    #[model]
    #[derive(Authenticatable)]
    pub struct User {
        pub id: i64,
        pub email: String,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
        pub role: Role,
    }

    //#region users-and-access/impersonation/can-be-impersonated
    use halogen::accounts::HasImpersonation;

    impl HasImpersonation for User {
        fn can_impersonate(&self) -> bool {
            self.role == Role::Admin
        }

        fn can_be_impersonated(&self) -> bool {
            self.role == Role::Staff
        }

        async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Self>> {
            User::find(id).await
        }
    }
    //#endregion users-and-access/impersonation/can-be-impersonated
}

pub mod add_action {
    //#region users-and-access/impersonation/2
    use halogen::action::{Actions, EditAction, ImpersonateAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::auth::policy;

    use crate::models::User;

    /// Admins look after the team, whose members join and leave elsewhere.
    pub struct TeamPolicy;

    #[policy]
    impl TeamPolicy {
        pub fn view_any(user: &User) -> bool {
            user.is_admin()
        }

        pub fn create(_user: &User) -> bool {
            false
        }

        pub fn update(user: &User, _member: &User) -> bool {
            user.is_admin()
        }

        pub fn delete(_user: &User, _member: &User) -> bool {
            false
        }
    }

    #[halogen::resource(
        model = User,
        policy = TeamPolicy,
        slug = "team",
        record_title_attribute = User::name
    )]
    impl halogen::ResourceHooks for TeamResource {
        fn form(form: Form<User>) -> Form<User> {
            form.components((TextInput::new(User::name).required().max_length(255),))
        }

        fn table(table: Table<User>) -> Table<User> {
            table.columns((
                TextColumn::new(User::name).searchable(),
                TextColumn::new(User::email),
            ))
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<EditAction>().add::<ImpersonateAction>()
        }
    }
    //#endregion users-and-access/impersonation/2
}

pub mod enable_action_feature {
    pub use super::add_action::TeamResource;

    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region users-and-access/impersonation/panel
            .impersonation()
            .resource::<TeamResource>()
        //#endregion users-and-access/impersonation/panel
    }
}
