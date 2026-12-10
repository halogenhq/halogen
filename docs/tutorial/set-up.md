---
title: Set up the shop
description: Create Shop's application, assign team roles, install Halogen, seed two users and open the branded panel.
type: tutorial
related:
  - getting-started/installation
  - users-and-access/panel-access
  - panels/branding
  - tutorial/products
prerequisites:
  - tutorial/index
---

Create the application and its team accounts, then install a panel at `/admin`. By the end of the chapter, Olivia and Sam can log in and see Shop's brand above an empty dashboard.

## Before you start

Have the tools and database from the [Introduction](index.md#what-you-need) ready. No application code exists yet.

## The application has its database and dependencies

Create the application and choose Rust when prompted:

```shell
laravel new shop
cd shop
```

Set the application's name and database connection:

```ini {title=".env"}
APP_NAME=Shop
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres@127.0.0.1/shop
```

Add the panel and renderer crates before declaring the user role:

```shell
cargo add halogen halogen-react
```

For MySQL or SQLite, replace the application's `database-postgres` feature with `database-mysql` or `database-sqlite`, and set its connection URL following the [database guide](https://laravel.com/rust/docs/0.x/database). Leave the migrations unapplied until the role column is declared below. The application directory holds `Cargo.toml` and `.env`, ready for the user model.

## Every user has a role

Replace `src/models/user.rs` with the team model. Its factory creates admins unless the `staff` state says otherwise:

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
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
    /// Packs and ships the orders and looks after the customers, and reads the catalog.
    Staff,
}

/// A member of the shop's team, who logs in to the panel with their email and password.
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
# fn main() {}
```

Export the model and the role from `src/models/mod.rs` with `pub use user::{Role, User, UserFactory};`. Add the required `role` column to the application's users migration:

```rust,standalone_crate {title="database/migrations/0001_01_01_000000_create_users_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.string("role"); // [!code ++]
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
# fn main() {}
```

Run `cargo check`. The model and the migration agree on the role values `admin` and `staff`.

## The panel is installed

Add the provider registration below to the existing `configure` builder in `src/app.rs`. Keep its migrations, authentication, routing and middleware calls:

```rust,standalone_crate {title="src/app.rs"}
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        // Keep the existing migrations, authentication, routing and middleware.
        .with_providers(|providers| {
            providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
        })
}
# fn main() {}
```

Run the installer:

```shell
laravel halogen:install
```

It writes `src/admin/mod.rs`, `src/admin/dashboard.rs`, `src/policies/admin.rs` and `tests/panel_boots.rs`, declares the application modules and registers the panel in `src/app.rs`. [Test the shop](tests.md) runs the generated boot test. Remove the temporary `HalogenServiceProvider` registration and keep `providers.add(admin::panel());`.

The required role keeps the installer's user command from creating a complete user, so the installer prints that command for you to finish. Use the team seeder below instead. Check that the generated panel and boot test files exist before you continue.

## The panel admits the team

Replace the generated access policy with Shop's rule:

```rust,standalone_crate {title="src/policies/admin.rs"}
# use app::*;
use laravel::auth::policy;

use crate::models::User;

/// Who may enter the panel, beside what each resource's policy lets them do there.
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    /// The whole team: every user is an admin or one of the staff.
    pub fn view_panel(_user: &User) -> bool {
        true
    }
}
# fn main() {}
```

:::warning
Shop gives accounts only to its team. If customers also have accounts in your application, restrict this rule to team roles before they can sign in.
:::

[Decide who may use a panel](../users-and-access/panel-access.md) covers access rules. With this file saved, both `Admin` and `Staff` pass the panel's entry check, in production too.

## The team can log in

Create the team seeder:

```rust,standalone_crate {title="database/seeders/team.rs"}
# use app::*;
use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Role, User};

/// The shop's team: an admin and one of the staff, who both log in with the password
/// `password`.
const TEAM: [(&str, &str, Role); 2] = [
    ("Olivia Martin", "admin@example.com", Role::Admin),
    ("Sam Rivera", "staff@example.com", Role::Staff),
];

#[seeder]
pub async fn team() -> laravel::Result<()> {
    for (name, email, role) in TEAM {
        create!(User {
            name,
            email,
            email_verified_at: laravel::now(),
            password: "password",
            role,
        })
        .await?;
    }

    Ok(())
}
# fn main() {}
```

Declare `mod team;` and `pub use team::team;` in `database/seeders/mod.rs`, and replace the default seeder's test-user creation with a call to this function:

```rust,standalone_crate {title="database/seeders/mod.rs"}
# use app::seeders::team;
use laravel::db::seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    team().await?;

    Ok(())
}
# fn main() {}
```

:::warning
`migrate:fresh` drops every table. Run it only against the development database you created for Shop.
:::

```shell
laravel migrate:fresh --seed
```

The seed creates Olivia Martin at `admin@example.com` and Sam Rivera at `staff@example.com`. Both use the development password `password`.

## The dashboard carries Shop's brand

Copy `logo.svg`, `logo-dark.svg` and `favicon.svg` from Shop's [`public` directory](https://github.com/halogenhq/halogen/tree/main/rust/examples/shop/public) into your application's `public/`. Replace the generated dashboard with `ShopDashboard`:

```rust,standalone_crate {title="src/admin/dashboard.rs"}
# use app::*;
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
# fn main() {}
```

Keep `pub mod dashboard;` and `pub mod resources;` at the top of `src/admin/mod.rs`, then use this panel declaration:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use app::admin::dashboard;
use halogen::{Colors, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

/// The shop's panel at `/admin`, where the team ships the orders and keeps the catalog.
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
# fn main() {}
```

Start the application:

```shell
laravel dev
```

Open `/admin` at the address `laravel dev` prints. Log in as Olivia, log out, then log in as Sam. Each account reaches the empty dashboard, with the shop's logo in the sidebar and the user's name in the menu.

## What you built

- A user model with `Admin` and `Staff` roles.
- A panel at `/admin` with a team access policy.
- A seeder for two development accounts.
- A branded dashboard ready for resources and widgets.

## Next

[Manage products](products.md)
