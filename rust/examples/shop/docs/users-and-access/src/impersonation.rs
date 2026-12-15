//! The samples of docs/rust/users-and-access/impersonation.md.

pub mod declare_who_can_act {
    //#region users-and-access/impersonation/1
    use halogen::auth::HasImpersonation;
    use laravel::auth::{Authenticatable, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::model::model;

    #[derive(
        Clone,
        Copy,
        Debug,
        PartialEq,
        Eq,
        serde::Serialize,
        serde::Deserialize,
        laravel::Enum,
    )]
    pub enum Role {
        Admin,
        Staff,
    }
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
    impl User {
        pub fn is_admin(&self) -> bool {
            self.role == Role::Admin
        }
    }

    /// Admins see the panel as one of the staff sees it, and nobody acts as an admin.
    impl HasImpersonation for User {
        fn can_impersonate(&self) -> bool {
            self.is_admin()
        }

        async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Self>> {
            User::find(id).await
        }
    }
    //#endregion users-and-access/impersonation/1
}

pub mod enable_action_feature {
    //#region users-and-access/impersonation/2
    use halogen::action::{Actions, EditAction, ImpersonateAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::auth::{Access, policy};

    use crate::models::User;

    /// The team's list, which only admins manage.
    pub struct TeamPolicy;

    #[policy]
    impl TeamPolicy {
        pub fn view_any(user: &User) -> Access {
            match user.is_admin() {
                true => Access::allow(),
                false => Access::deny("Only an admin manages the team."),
            }
        }

        pub fn create(_user: &User) -> bool {
            false
        }

        pub fn update(user: &User, _member: &User) -> bool {
            user.is_admin()
        }

        pub fn delete(user: &User, member: &User) -> bool {
            user.is_admin() && user.id != member.id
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
            form.components((
                TextInput::new(User::name).required().max_length(255),
                TextInput::new(User::email).email().required().unique(),
            ))
        }

        fn table(table: Table<User>) -> Table<User> {
            table.columns((
                TextColumn::new(User::name)
                    .description(User::email)
                    .searchable(),
                TextColumn::new(User::role).badge(),
            ))
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<EditAction>().add::<ImpersonateAction>()
        }
    }
    use halogen::Panel;
    use halogen_react::React;

    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .impersonation()
            .resource::<TeamResource>()
    }
    //#endregion users-and-access/impersonation/2
}
