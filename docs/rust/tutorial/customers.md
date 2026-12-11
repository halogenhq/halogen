---
title: Manage customers
description: Add customer contact records, allow team maintenance and reserve deletion for admins before connecting orders.
type: tutorial
related:
  - forms/relationship-select
  - tables/text-column
  - resources/authorization
  - tutorial/orders
prerequisites:
  - tutorial/roles
---

Add a customer list with contact details and a validated form. Both team roles can maintain customer information; only admins can delete a customer.

![Shop's finished orders list with customer names beside each order.](../../../art/orders-light.webp)

This chapter creates the customer records used by that list. The next chapter connects them to orders and adds order counts.

## Before you start

Finish [Decide who does what](roles.md). Keep the catalog policies and both team accounts.

## Customers have a model and contact storage

Create the customer migration:

```rust,standalone_crate {title="database/migrations/0001_01_01_000003_create_customers_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.string("phone").length(32).nullable();
            table.string("country").length(100);
            table.timestamps();

            // The list's sort by name, and the dashboard's new customers.
            table.index(["name"]);
            table.index(["created_at"]);
        })
        .await
}
# fn main() {}
```


Write the model, policy and factory:

```rust,standalone_crate {title="src/models/customer.rs"}
# use app::*;
use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Someone who buys from the shop.
#[model]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub country: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

}

/// The whole team looks after the customers, and only an admin deletes one.
pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _customer: &Customer) -> bool {
        true
    }

    pub fn delete(user: &User, _customer: &Customer) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin deletes a customer."),
        }
    }
}

#[factory(Customer)]
pub struct CustomerFactory;

impl CustomerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
        create!(Customer {
            name: fake.name(),
            email: fake.unique().email(),
            country: "United States",
        })
    }
}
# fn main() {}
```


Declare `mod customer;` and export `Customer`, `CustomerFactory` and `CustomerPolicy` from the models module. There is no `Order` dependency yet. The next chapter adds the relation after its order model exists.

Run `laravel migrate` and `cargo check`. The database gains contact storage, and the factory provides records for request tests. The unique email constraint backs the form's duplicate-email check.

## The team has a customer form and list

Write the resource:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Customer, CustomerPolicy};

/// The people who buy from the shop and their contact details.
#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    navigation_icon = Icon::Users,
    navigation_group = Department::Sales,
    navigation_sort = 2,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::phone).tel().max_length(32),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name)
                .description(Customer::email)
                .sortable()
                .searchable(),
            TextColumn::new(Customer::country).sortable(),
            TextColumn::new(Customer::created_at)
                .label("Customer since")
                .date()
                .sortable(),
        ))
    }
}
# fn main() {}
```


The name column displays email as its description. Country and signup date can be sorted. The email field validates format and uniqueness, while optional phone input is bounded to 32 characters.

The policy allows both roles to create and update contacts. Its deletion denial supplies the message **Only an admin deletes a customer.** [Resource authorization](../resources/authorization.md) covers how those answers reach page actions and direct requests.

Declare and export `CustomerResource` from the resources module. The Sales group used by its declaration is added in the following panel function.

## Customers appear under Sales

Keep the panel module's declarations and replace the group enum and panel function with:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use app::admin::{dashboard, resources};
use halogen::form::FormDefaults;
use halogen::{Colors, Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .colors(Colors::new().primary("#3654d5"))
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        // Orders are placed and shipped to the minute.
        .form_defaults(FormDefaults::new().without_seconds())
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::CustomerResource>()
        .resource::<resources::ProductResource>()
        .resource::<resources::CategoryResource>()
}
# fn main() {}
```


Reload `/admin` and open **Customers**. Create a customer with a name, unique email and country. Search for part of that name and sort by signup date.

As Sam, change a contact's phone and save it. Deletion remains denied. As Olivia, deletion is permitted subject to database relationships; don't delete a customer whose order history you need to retain.

The finished customer resource will also count related orders. That column needs an `orders` relation and a registered order resource, so it arrives with the complete relation graph in [Connect customers, products and orders](orders.md).

## What you built

- Customer storage, policy and factory.
- A validated contact form and searchable list.
- Sales navigation for customer work.
- Staff maintenance with admin-only deletion.

## Next

[Connect customers, products and orders](orders.md)
