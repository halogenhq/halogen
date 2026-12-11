---
title: Set up the shop
description: Create the application, define team roles, install the panel and sign in with two development accounts.
type: tutorial
related:
  - getting-started/installation
  - users-and-access/panel-access
  - panels/branding
  - tutorial/products
prerequisites:
  - tutorial
---

Create Shop's application and a team-only panel at `/admin`. Olivia and Sam will sign in as Admin and Staff and see an empty dashboard carrying the store's brand.

![Shop's finished dashboard with its brand and sales summaries.](../../../art/dashboard-light.webp)

The dashboard starts empty in this chapter. The [dashboard chapter](dashboard.md) adds the sales summaries shown above.

## Before you start

Read [Build the Shop](index.md) and prepare its tools and database. Begin with a fresh application directory.

## The application connects to its database

Create the application, choose Rust when prompted and configure its connection:

```shell
laravel new shop
cd shop
```

```ini {title=".env"}
APP_NAME=Shop
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres@127.0.0.1/shop
```

```shell
cargo add halogen halogen-react
```


Use a database dedicated to this tutorial. For MySQL or SQLite, choose the matching framework driver feature and connection settings from the [database reference](../reference/databases.md). Leave migrations unapplied until the role column is present.

The application root contains `Cargo.toml` and `.env`. Dependency resolution records Halogen and its renderer together in `Cargo.lock`.

## Every user has a role

Replace the user declaration with the team model and its factory:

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


Export `Role`, `User` and `UserFactory` from the models module. The factory defaults to Admin, while `staff()` creates the second role used by policy tests.

Give the users table its required role column:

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


Keep the framework's other starter migrations, including password-reset and job tables where supplied. `cargo check` should accept the model and migration declarations before you proceed.

## The installer registers a team panel

Add the command provider inside the existing application configuration, retaining the starter's authentication, migrations and routing:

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

```shell
laravel halogen:install
```


Read the installer's report for module or provider edits it leaves to you. Keep the generated `providers.add(admin::panel());` registration and remove the temporary command provider afterward. The panel supplies those commands itself.

Use this access policy for the application's team-only user table:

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


Both defined roles enter the panel. [Panel access](../users-and-access/panel-access.md) explains how this entry rule differs from resource permissions.

:::warning
This user table contains only team members. If your application also creates customer accounts, restrict panel entry to team roles before allowing those accounts to sign in.
:::

The panel and its generated `tests/panel_boots.rs` file should exist before the next step. The required role is why this tutorial uses its own seeder instead of the generic user command.

## The database has two team accounts

Create the team seeder and call it from the default seeder:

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


Declare and export `team` in the seeders module. This seeder writes Olivia at `admin@example.com` and Sam at `staff@example.com`, both using the development password `password`.

:::warning
The reset command drops every table on the configured connection. Use only the disposable development database selected for Shop.
:::

```shell
laravel migrate:fresh --seed
```


The migrations and seeders populate the team table. Keep these accounts out of production; deployment uses the real team's accounts.

## The team sees the store's brand

Take `logo.svg`, `logo-dark.svg` and `favicon.svg` from Shop's [public directory](https://github.com/halogenhq/halogen/tree/main/rust/examples/shop/public). Create the empty dashboard and configure its panel:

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


Keep `pub mod dashboard;` and `pub mod resources;` in the panel module, with an empty resources module until the next chapter. Start development:

```shell
laravel dev
```


Open `/admin` at the printed address. Sign in first as Olivia and then as Sam. Both reach the empty dashboard, with the matching logo for the selected colour mode. Their resource permissions arrive in the following chapters.

## What you built

- A Laravel for Rust application with its database connection.
- A user role and factories for both team roles.
- An installed panel and explicit team access rule.
- Development accounts and a branded empty dashboard.

## Next

[Manage products and categories](products.md)
