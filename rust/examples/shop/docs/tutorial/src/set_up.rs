//! The samples of docs/rust/tutorial/set-up.md.

pub mod every_user_has_role {
    //#region tutorial/set-up/4
    use laravel::auth::{Authenticatable, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::model::{Faker, IntoCreate, create, factory, model};
    use laravel::time::Timestamp;
    use serde::{Deserialize, Serialize};

    /// What a member of the shop's team does, which decides what the panel lets them do.
    #[derive(
        Clone,
        Copy,
        Debug,
        PartialEq,
        Eq,
        Serialize,
        Deserialize,
        laravel::Enum,
        halogen::HasLabel,
        halogen::HasOptions,
    )]
    #[serde(rename_all = "snake_case")]
    pub enum Role {
        /// Runs the shop: the catalog, the customers and every order.
        Admin,
        /// Packs and ships the orders and looks after the customers, and reads the
        /// catalog.
        Staff,
    }

    /// A member of the shop's team, who logs in to the panel with their email and
    /// password.
    #[model]
    #[derive(Authenticatable)]
    pub struct User {
        pub id: i64,
        pub name: String,
        pub email: String,
        pub email_verified_at: Option<Timestamp>,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
        pub role: Role, // [!code ++]
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }

    impl User {
        pub fn is_admin(&self) -> bool {
            self.role == Role::Admin
        }
    }

    #[factory(User)]
    pub struct UserFactory;

    /// An admin, unless a state says otherwise.
    impl UserFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
            create!(User {
                name: fake.name(),
                email: fake.unique().email(),
                email_verified_at: laravel::now(),
                password: "password",
                role: Role::Admin, // [!code ++]
            })
        }

        pub fn staff(self) -> Self {
            self.state(|user, _| user.role(Role::Staff))
        }
    }
    //#endregion tutorial/set-up/4
}

pub mod installer_registers_team_panel {
    //#region tutorial/set-up/6
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure()
            // Keep the existing migrations, authentication, routing and middleware.
            .with_providers(|providers| {
                providers
                    .add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
            })
    }
    //#endregion tutorial/set-up/6
}

pub mod team_sees_stores_brand {
    //#region tutorial/set-up/12
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::models::User;

    /// The panel's home page: how the shop did over the last month.
    pub struct ShopDashboard;

    impl PanelPage for ShopDashboard {
        type User = User;
        const SLUG: &'static str = "";
    }

    impl Dashboard for ShopDashboard {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
        }
    }
    //#endregion tutorial/set-up/12
}

pub mod team_sees_stores_brand_2 {
    use crate::admin::dashboard;
    //#region tutorial/set-up/13
    use halogen::{Colors, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// The shop's panel at `/admin`, where the team ships the orders and keeps the
    /// catalog.
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .brand_logo("/logo.svg")
            .dark_mode_brand_logo("/logo-dark.svg")
            .brand_logo_height("1.75rem")
            .favicon("/favicon.svg")
            .colors(Colors::new().primary("#3654d5"))
            .dashboard::<dashboard::ShopDashboard>()
    }
    //#endregion tutorial/set-up/13
}
