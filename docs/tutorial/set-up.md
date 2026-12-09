---
title: Set up the shop
description: Create a Laravel for Rust app, give its users a role, install Halogen, seed the team and log in to the shop's empty panel.
type: tutorial
related:
  - getting-started/installation
  - users-and-access/panel-access
  - panels/branding
  - tutorial/products
prerequisites:
  - tutorial/index
---

This chapter creates Shop: a new Laravel for Rust app whose users are the shop's team, each an admin or one of the staff, with Halogen installed and the shop's brand on the panel. At the end you log in at `/admin` as the shop's admin and land on an empty dashboard.

## Before you start

You need Rust 1.99 or later, the `laravel` command and a PostgreSQL server, as the [Introduction](index.md#what-you-need) lists.

## A new app answers on your machine

Create the app. When `laravel new` asks for a language, choose Rust:

```shell
laravel new shop
cd shop
```

The app's `.env` names its database. Point it at a database for the shop, and give the app the shop's name, which the panel shows in each page's title:

```ini {title=".env"}
APP_NAME=Shop
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres@127.0.0.1/shop
```

On MySQL or SQLite, swap the app's `database-postgres` feature in `Cargo.toml` for `database-mysql` or `database-sqlite`, and set the URL as the [database guide](https://laravel.com/rust/docs/0.x/database.md) shows. Don't run the migrations yet: the next step changes the users' table first.

## Every user has a role

Shop's users are its team. An admin runs the whole shop, and the staff ship the orders, look after the customers and read the catalog. A `Role` enum on the user model says which. Replace the `User` model with this one:

```rust,standalone_crate {title="src/models/user.rs"}
# use app::*;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// What a member of the shop's team does, which decides what the panel lets them do.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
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

`laravel::Enum` stores the role as text, `admin` or `staff`. `halogen::HasLabel` gives each variant the label the panel shows, "Admin" and "Staff", and `halogen::HasOptions` lists them for a select. `src/models/mod.rs` exports the enum beside the model: `pub use user::{Role, User, UserFactory};`.

The users' table gets the column. Nothing has run yet, so edit the app's first migration in place:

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

`cargo check` passes once both files are saved.

## Halogen is installed

Add Halogen and its React renderer, which draws the panel in the browser:

```shell
cargo add halogen halogen-react
```

Register Halogen's commands in `src/app.rs`, in a `with_providers` call at the end of `configure`'s builder:

```rust,standalone_crate {title="src/app.rs"}
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        // .with_migrations(..), .with_auth(..), .with_routing(..) and .with_middleware(..)
        // stay as they are.
        .with_providers(|providers| { // [!code ++]
            providers.add(halogen::HalogenServiceProvider::<halogen_react::React>::new()); // [!code ++]
        }) // [!code ++]
}
# fn main() {}
```

Then install the panel:

```shell
laravel halogen:install
```

The installer writes the panel in `src/admin/mod.rs` with its dashboard in `src/admin/dashboard.rs`, the rule of who may enter it in `src/policies/admin.rs`, and `tests/panel_boots.rs`, the test that the panel boots, which [Test the shop](tests.md) runs. It declares the `admin` and `policies` modules in `src/lib.rs` and registers the panel in `src/app.rs`.

It also prints the code of a `make:halogen-user` command for you to finish, because `User` requires a `role` that the command doesn't set. Shop seeds its team instead, two steps down, so leave it.

The panel registers the same commands as the provider, so you can delete the three lines you added to `src/app.rs`, leaving the panel's own `providers.add(admin::panel());`.

## The whole team gets in

The installer's rule lets users in only while `APP_ENV` is `local` or `testing`, so that a panel nobody configured stays closed in production. Every user of Shop is a member of its team, so the rule lets every user in. Replace the file:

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
This rule is right for Shop because only the team has accounts. An app whose customers log in too needs a rule that tells them apart, such as `user.role == Role::Admin`, or customers reach the panel.
:::

What the rule decides, and how it differs from each resource's policy, is in [Decide who may use a panel](../users-and-access/panel-access.md).

## The team can log in

Shop's seed creates its team: an admin and one of the staff, who both log in with the password `password`. Add a seeder for them:

```rust,standalone_crate {title="database/seeders/team.rs"}
# use app::*;
use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Role, User};

/// The shop's team: an admin and one of the staff, who both log in with the password `password`.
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

Declare it in `database/seeders/mod.rs` with `mod team;` and `pub use team::team;`, and make the default seeder call it in place of the test user it creates:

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

Create the tables and seed them:

```shell
laravel migrate:fresh --seed
```

If the database doesn't exist yet, the command offers to create it. The seed prints each seeder with its time and ends with "Database seeded."

## The panel wears the shop's brand

Copy Shop's logo, its dark-mode logo and its favicon from [`examples/shop/public`](https://github.com/halogenhq/halogen/tree/main/examples/shop/public) into your app's `public/`: `logo.svg`, `logo-dark.svg` and `favicon.svg`. Then give the panel the brand and the shop's blue. The dashboard is the shop's home page, so name it `ShopDashboard`:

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

The panel's file starts with the installer's `pub mod dashboard;` and `pub mod resources;`, followed by the panel:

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
        .brand_logo("/logo.svg") // [!code ++]
        .dark_mode_brand_logo("/logo-dark.svg") // [!code ++]
        .brand_logo_height("1.75rem") // [!code ++]
        .favicon("/favicon.svg") // [!code ++]
        .colors(Colors::new().primary("#3654d5")) // [!code ++]
        .dashboard::<dashboard::ShopDashboard>()
}
# fn main() {}
```

Start the app:

```shell
laravel dev
```

Open `/admin` at the address that `laravel dev` prints, such as `http://127.0.0.1:8000/admin`. The panel sends you to its login page. Log in as `admin@example.com` with the password `password`, and the panel opens on Shop's dashboard: the logo in the sidebar, Olivia Martin in the user menu, and no widgets yet. Log out and in again as `staff@example.com`, and Sam Rivera gets the same empty panel.

## What you built

- A Laravel for Rust app whose users carry a `Role`, `Admin` or `Staff`.
- Halogen installed, with a panel at `/admin` that lets the whole team in.
- A deterministic seed of the shop's two members of staff.
- The shop's brand on the panel, and a dashboard to fill in later.

## Next

[Manage products](products.md) gives the catalog its tables, its models, and a list and a form for products.
