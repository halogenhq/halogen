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

List its searchable columns in `globally_searchable_attributes`:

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

Open the palette with `Cmd+K`, `Ctrl+K` or the top-bar search trigger. Matching customers appear beneath navigation results in their own group. Each result uses the [`record_title_attribute`](resource-attribute.md#arguments) and opens View when `view = true` and the policy permits it, otherwise Edit when allowed.

Columns are typed; misspelled names and columns from another model fail compilation. A resource without this attribute isn't searched. The default limit is 10 results per resource; [limit and order the results](#limit-and-order-the-results) to change it.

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

Each result still represents one order. Other relation kinds and a relation from another model fail compilation:

```text
a related column is `(Order::relation, Related::column)`, through a `#[belongs_to]` relation of `Order`
```

## Show details under each result

Return labelled values from `global_search_result_details`. Use `modify_global_search_query` to eager-load the relations those details read:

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

The palette displays lines such as **Customer: Olivia Martin** below the title. Eager loading avoids a separate relation query per result. The query hook runs after the [resource scope](scoping.md) and search conditions.

## Change a result's title or URL

Override the title and destination in the resource:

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

Returning `None` from the URL hook preserves the default destination. Only records passing View or update authorization can become results, regardless of a custom URL.

Relative URLs and `http`, `https`, `mailto` and `tel` schemes are accepted. An unsafe scheme drops the result and reports the configuration error through `laravel::report`.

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

These actions navigate. Server actions run from the record's pages.

## Limit and order the results

Configure the resource's limit, group position and term splitting:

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
| `global_search_results_limit` | 10 | Maximum results; must be at least 1 |
| `global_search_sort` | 0 | Group order, lowest first; ties use registration order |
| `split_global_search_terms` | Table setting | Set `false` to match the complete search text |

The palette doesn't count or paginate results. These arguments require searchable attributes:

```text
`global_search_results_limit` tunes the global search, which needs the columns it looks in: `globally_searchable_attributes = [Order::title, (Order::user, User::name)]`
```

## What the search shows to whom

A denied `view_any` skips the resource without querying it. Search starts inside its scope and the request's [tenant](../panels/tenancy.md), excluding trash. Each matching record then needs View or update access.

Searchable columns withheld by `visible_when` or `visible_to` aren't searched for that user. The browser receives titles, details and links, rather than serialized models.

Term splitting follows the table configuration, including quoted phrases. Each term must match an available column. More than 50 terms are treated as one. Full-text and engine searches use their indexes when the global columns meet their coverage requirements; other text columns use the table's applicable [search mode](../tables/search.md), with Contains as the fallback for FullText and Engine.

## Set the panel's search

Set debounce and key bindings on the panel, or disable record search:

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

Debounce defaults to 500 ms and must not exceed five seconds. The default primary shortcut is K, rendered as `Cmd+K` or `Ctrl+K`. Empty key bindings prevent boot. `without_global_search()` leaves navigation and action commands available.

Requests trim the search and cap it at 1,000 characters. Empty text runs no query. Resources run four at a time within a two-second total budget; slow resources are omitted and logged. The endpoint allows 60 searches per user per minute, then answers `429` and displays the throttled state.

## Search a nested resource's records

Declare searchable columns on the [nested resource](nested-resources.md):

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

Its search joins the parent's scope and checks that the user may view that parent. Missing or inaccessible parents exclude their children. Links point beneath the matching parent record.

## Test the search

Use the palette's request path through the test helpers:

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

`assert_global_search_result_missing` checks record exclusion; `assert_global_search_group_missing` checks an absent group. [Test resource pages and writes](../testing/resources.md) covers these assertions.

## Troubleshooting

### A resource's group never shows

Check searchable attributes, `view_any` and the panel's search setting. A query exceeding the search budget also omits the group and logs a warning.

### A record the list shows isn't a result

Check its View or update ability and the user's access to the searched columns. List membership alone doesn't grant record-page access.

## See also

- Reference: [`#[halogen::resource]`](resource-attribute.md)
- Concept: [Authorization](../core-concepts/authorization.md)
- How-to: [Scope the records a user sees](scoping.md)
- Reference: [Command palette and keyboard shortcuts](../panels/command-palette.md)
