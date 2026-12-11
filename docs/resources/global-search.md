---
title: Make records findable from global search
description: Search typed resource columns from the command palette, customize result links and details, and enforce scoped access.
type: how-to
related:
  - panels/command-palette
  - resources/authorization
  - tables/search
  - resources/resource-attribute
prerequisites:
  - resources
filament: Global search
roadmap: [P12]
---

Find orders and customers from any panel page through the command palette.

Before you start: [Create a resource](create-a-resource.md). Search results appear in the [command palette](../panels/command-palette.md).

## Make a resource searchable

List the columns the search looks in with `globally_searchable_attributes`:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name,
    globally_searchable_attributes = [Customer::name, Customer::email]
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

Open the palette with `Cmd+K`, `Ctrl+K` or the top bar's search trigger. Matching customers appear beneath the navigation results in a group of their own. The group's heading is the resource's navigation label, **Customers**, the words its sidebar item shows. Each result is titled by the [`record_title_attribute`](resource-attribute.md#arguments). It opens the View page when `view = true` and the policy permits it, and otherwise the Edit page when the user may update the record.

The columns are typed, so a misspelled name or a column of another model fails to compile. A resource without the argument isn't searched. Each resource shows at most 10 results; [limit and order the results](#limit-and-order-the-results) to change that.

## Search a related record's column

Pair a belongs-to relation with the related model's column:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

Each result is still one order. Another kind of relation, or a relation of another model, fails to compile:

```text
a related column is `(Order::relation, Related::column)`, through a `#[belongs_to]` relation of `Order`
```

## Show details under each result

Return labelled values from `global_search_result_details`. Each label is a [`Label`](https://docs.rs/halogen/latest/halogen/i18n/struct.Label.html): words, or a key of your [catalog](../panels/languages.md#label-your-own-fields-from-a-catalog), which the panel words in the request's locale. Use `modify_global_search_query` to eager-load the relations that the details read:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::i18n::Label;
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
)]
impl OrderResource {
    fn modify_global_search_query(
        query: Builder<Order>,
        _search: &str,
    ) -> Builder<Order> {
        query.with(Order::customer)
    }

    fn global_search_result_details(order: &Order) -> Vec<(Label, String)> {
        vec![
            ("Customer".into(), order.customer.name.clone()),
            ("Total".into(), format!("${}", order.total)),
        ]
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

The palette shows lines such as **Customer: Olivia Martin** under the title. The eager load spares a relation query per result. The query hook runs after the [resource's scope](scoping.md) and the search's conditions.

A detail's value is yours to format. Format a date or an amount in the request's locale and time zone yourself, as the panel's own pages do, since the palette shows the value as it arrives.

## Change a result's title or URL

Override the title and the destination in the resource:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Customer, Order, OrderPolicy};
# #[halogen::resource(
#     model = Order,
#     policy = OrderPolicy,
#     record_title_attribute = Order::number,
#     globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
# )]
# impl OrderResource {
fn global_search_result_title(order: &Order) -> String {
    format!("Order #{}", order.number)
}

/// An order opens on the list, searched by its number, beside its row's actions.
fn global_search_result_url(order: &Order) -> Option<String> {
    Some(format!("/admin/orders?search={}", order.number))
}
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required().max_length(20),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number).searchable(),))
#     }
# }
# fn main() {}
```

`None` from the URL hook keeps the default destination. Only a record that the user may view or update becomes a result, whatever URL the hook returns.

The hook may return a relative URL or one with the `http`, `https`, `mailto` or `tel` scheme. Any other scheme drops the result and reports the mistake through `laravel::report`.

## Add actions to a result

Return [URL actions](../actions/url-actions.md) to place links beside a result:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::action::UrlAction;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name,
    globally_searchable_attributes = [Customer::name, Customer::email]
)]
impl CustomerResource {
    fn global_search_result_actions() -> Vec<UrlAction<Customer>> {
        vec![
            UrlAction::new("Email")
                .url_using(|customer: &Customer| format!("mailto:{}", customer.email)),
        ]
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

These actions only navigate. Server actions run from the record's pages.

## Limit and order the results

Set the resource's limit, its group's position and how the search splits its terms:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Customer, Order, OrderPolicy};
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)],
    global_search_results_limit = 5,
    global_search_sort = 1
)]
impl OrderResource {
    // ...
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required().max_length(20),))
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number).searchable(),))
#     }
}
# fn main() {}
```

| Argument | Default | Meaning |
|---|---|---|
| `global_search_results_limit` | 10 | The most results the group shows, at least 1 |
| `global_search_sort` | 0 | The group's place, lowest first; ties keep the order of registration |
| `split_global_search_terms` | The table's setting | `false` matches the whole search text |

The palette neither counts nor pages the results. These arguments need searchable attributes:

```text
`global_search_results_limit` tunes the global search, which needs the columns it looks in: `globally_searchable_attributes = [Order::title, (Order::user, User::name)]`
```

## What the search shows to whom

A denied `view_any` skips the resource without a query. The search starts inside the resource's scope and the request's [tenant](../panels/tenancy.md), and leaves the trash out. Each matching record then needs the user's view or update ability.

A searchable column that `visible_when` or `visible_to` withholds from a user isn't searched for that user. The browser receives titles, details and links, never the serialized models.

The terms split as the table splits them, quoted phrases included. Each term must match one of the columns the user may search. More than 50 terms count as one. Full-text and engine searches read their indexes when the global columns are the ones those indexes cover. Other text columns use the table's [search mode](../tables/search.md), with Contains standing in for FullText and Engine.

## Set the panel's search

Set the debounce and the key bindings on the panel, or turn the record search off:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use std::time::Duration;

use halogen::{Key, KeyBinding, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .global_search_debounce(Duration::from_millis(300))
        .global_search_key_bindings([
            KeyBinding::primary(Key::K),
            KeyBinding::primary(Key::Slash),
        ])
}
# fn main() {}
```

The debounce defaults to 500 ms and can't exceed five seconds. The default shortcut is the primary key with K, shown as `Cmd+K` or `Ctrl+K`. An empty list of key bindings stops the boot. `without_global_search()` keeps the palette's navigation and action commands.

Each request trims the search and keeps its first 1,000 characters. Empty text runs no query. Resources run four at a time within a total budget of two seconds, and a slow one is left out and logged. The endpoint takes 60 searches per user per minute, then answers `429`, which the palette shows as throttled.

## Search a nested resource's records

Declare the searchable columns on the [nested resource](nested-resources.md):

```rust,ignore {title="src/admin/resources/order_items.rs"}
#[halogen::resource(
    model = OrderItem,
    policy = OrderItemPolicy,
    parent = OrderResource,
    parent_relationship = OrderItem::order,
    globally_searchable_attributes = [(OrderItem::product, Product::name)]
)]
impl OrderItemResource {
    // ...
}
```

Its search joins the parent's scope and checks that the user may view the parent. A child whose parent is missing or out of reach isn't a result. Each link leads under the matching parent record.

## Test the search

Run the palette's request through the test helpers:

```rust,no_run,test_harness {title="tests/global_search.rs"}
use app::admin::resources::{CustomerResource, OrderResource};
use app::models::{Customer, Order, User};
use halogen::ResourcePage;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_team_finds_an_order_by_its_customer(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let olivia = create!(Customer::factory() { name: "Olivia Martin" }).await?;
    let order = create!(Order::factory() { customer: &olivia }).await?;

    app.halogen::<User>()
        .global_search("olivia")
        .acting_as(&staff)
        .await
        .assert_global_search()
        .assert_global_search_result::<CustomerResource>(olivia.id)
        .assert_global_search_result_url::<OrderResource, _>(
            &order.number,
            ResourcePage::Edit(&order.number),
        );
    Ok(())
}
```

`assert_global_search_result_missing` checks that a record is left out, and `assert_global_search_group_missing` that a group is absent. [Test resource pages and writes](../testing/resources.md) covers these assertions.

## Troubleshooting

### A resource's group never shows

Check the searchable attributes, the policy's `view_any` and the panel's search setting. A query that runs past the search's budget also leaves its group out, with a warning in the log.

### A record the list shows isn't a result

Check the user's view or update ability on the record and their access to the searched columns. Being in the list doesn't open the record's pages.

## See also

- Reference: [`#[halogen::resource]`](resource-attribute.md)
- Concept: [Authorization](../core-concepts/authorization.md)
- How-to: [Scope the records a user sees](scoping.md)
- Reference: [Command palette and keyboard shortcuts](../panels/command-palette.md)
