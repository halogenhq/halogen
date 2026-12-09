---
title: Make records findable from global search
description: List the columns a resource's records are found by in the command palette, with details, actions and limits per resource.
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

Let the team find an order by its number, or a customer by their name or email, from the command palette on any page of the panel.

Before you start: the search runs in the [command palette](../panels/command-palette.md), over resources you have [created](create-a-resource.md).

## Make a resource searchable

List the columns that the search looks in, in `globally_searchable_attributes`:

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

`Cmd+K` or `Ctrl+K` opens the palette, and so does the search field in the top bar. Typing "olivia" lists the matching customers in a group of their own, each titled by its [`record_title_attribute`](resource-attribute.md#arguments), and Enter opens the customer. Navigation items stay at the top of the palette and the records come under them, one group per resource.

A result opens the record's View page when the resource has one and the policy's `view` allows it, and its edit page otherwise. The columns are typed: `Customer::nmae` fails `cargo check`, and so does a column of another model.

A resource is searched only when it lists its columns. Each searchable resource costs one query per search, so leave out the resources nobody looks up by name.

:::note[Coming from Filament]
Filament searches every resource that has a title attribute, and returns 50 records per resource. Halogen searches only the resources that list `globally_searchable_attributes`, and returns 10 records per resource unless [`global_search_results_limit`](#limit-and-order-the-results) says otherwise.
:::

## Search a related record's column

Write a column of a related record as a pair of the `#[belongs_to]` relation and the related model's column. The team finds an order by its number or by its customer's name:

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

Only a `#[belongs_to]` relation is allowed, since each result is one record with one related record. A has-many relation in the list fails to compile, and so does a pair whose first half isn't a relation of the resource's model:

```text
a related column is `(Order::relation, Related::column)`, through a `#[belongs_to]` relation of `Order`
```

## Show details under each result

Two orders of the same customer look alike in a list of numbers. `global_search_result_details` returns label and value pairs, which the palette shows under the result's title as `Customer: Olivia Martin`. Load what the details read in `modify_global_search_query`, so the search runs one query for every result rather than one per result:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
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

    fn global_search_result_details(order: &Order) -> Vec<(&'static str, String)> {
        vec![
            ("Customer", order.customer.name.clone()),
            ("Total", format!("${}", order.total)),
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

`modify_global_search_query` runs after the resource's [`query` scope](scoping.md) and the search's terms, never in their place, so it can add eager loads and conditions but can't widen what the user reaches.

## Change a result's title or URL

`global_search_result_title` replaces the record's title in the palette, and `global_search_result_url` sends a result somewhere other than its record's page, or returns `None` to keep that page. Both go in the resource's `impl`:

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

A custom URL never adds a record that the policy would drop: it only replaces the URL of a record the user may already `view` or `update`. It must be relative, or use `http`, `https`, `mailto` or `tel`. A result whose URL has another scheme, such as `javascript:`, is left out, and the panel reports the resource's bug through `laravel::report`.

## Add actions to a result

`global_search_result_actions` returns [URL actions](../actions/url-actions.md), which show as buttons beside the result. The team writes to a customer straight from the palette:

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
                .url(|customer: &Customer| format!("mailto:{}", customer.email)),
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

A result's actions only open URLs. An action that runs on the server, such as **Mark as shipped**, runs from the record's own pages.

## Limit and order the results

Three more arguments tune a resource's search:

| Argument | Takes | Does |
|---|---|---|
| `global_search_results_limit` | a `u64`, at least 1 | Returns at most that many records of the resource. 10 unless set. |
| `global_search_sort` | an `i32` | Places the resource's group among the others, lowest first. A resource without one counts as 0, and ties keep the order the panel registers the resources in. |
| `split_global_search_terms` | `true` or `false` | `false` searches for the whole text as typed. By default the search splits it as the table's search does. |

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

The palette shows no count and no further pages: it is scanned, not paged. Any of the three arguments without `globally_searchable_attributes` fails to compile, with an error that names it:

```text
`global_search_results_limit` tunes the global search, which needs the columns it looks in: `globally_searchable_attributes = [Order::title, (Order::user, User::name)]`
```

## What the search shows to whom

The search runs as the resource's list would, so it never shows a record that the list and the record's pages wouldn't:

- A resource is searched only for a user whom its policy lets `view_any`. For anyone else its query never runs, and its group is missing.
- The records come from the resource's [`query` scope](scoping.md), and from the request's tenant in a panel with [tenants](../panels/tenancy.md).
- Each record found is then checked on its own: it is a result only when the policy lets the user `view` or `update` it.
- A searchable column that the table shows only to some users, through `visible_when` or `visible_to`, is searched only for them. Otherwise which records match would tell its value.
- A result reaches the browser as its title, its details, its URL and its actions' labels and URLs, never as the record.

The search splits the text into terms, each of which a record must match in one of the columns, and matches them in the table's [search mode](../tables/search.md). A text of more than 50 terms is searched as one. When the table searches in `SearchMode::FullText` and the global search's text columns are exactly the table's searchable text columns, the search reads the full-text index, most relevant first. Otherwise it finds each term as `SearchMode::Contains` does, alike on every database.

## Set the panel's search

The search is on in every panel that has a searchable resource. Three of the panel's methods change it:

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

- `global_search_debounce` is how long the palette waits after the last keystroke before it searches: 500 ms unless set. Over 5 seconds, the panel fails to boot.
- `global_search_key_bindings` are the shortcuts that open the palette, `Cmd+K` or `Ctrl+K` unless set. The top bar's search field shows the first one. An empty list fails the boot.
- `without_global_search()` leaves records out of the palette, which keeps its pages and actions, whichever resources list columns.

Every search is trimmed and cut to 1,000 characters, and an empty one runs no query. The resources search four at a time within two seconds in all. A resource whose query takes longer is left out of that answer and logged, so one slow table never holds back the others. A user may search 60 times a minute; past that the palette shows that the search is throttled, and the endpoint answers `429`.

## Search a nested resource's records

A [nested resource](nested-resources.md) is searched through its parent. The team finds the orders that hold a product by the product's name, with each order's items nested under it:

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

The search joins the parent resource's own scope, so an item whose order the user may not `view` is never a result, and a record whose parent is missing is dropped rather than widening the search. A result's URL is the nested one, under its order.

## Test the search

`global_search` asks the panel's search as the palette does, and `assert_global_search` reads its groups:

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

`assert_global_search_result_missing` checks that a record isn't a result, and `assert_global_search_group_missing` that a resource found nothing or wasn't searched for the user. More in [Test resource pages and writes](../testing/resources.md).

## Troubleshooting

### A resource's group never shows

The policy's `view_any` refuses the user, the resource lists no `globally_searchable_attributes`, or the panel calls `without_global_search()`. A resource whose query runs past the two-second budget is also left out; its warning is in the log.

### A record the list shows isn't a result

The search checks `view` or `update` on each record, which the list doesn't need to show a row. A column the table hides from the user isn't searched for them either.

## See also

- Reference: [`#[halogen::resource]`](resource-attribute.md)
- Concept: [Authorization](../core-concepts/authorization.md)
- How-to: [Scope the records a user sees](scoping.md)
- Reference: [Command palette and keyboard shortcuts](../panels/command-palette.md)
