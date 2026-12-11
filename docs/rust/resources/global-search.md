---
title: Make records findable from global search
description: Search typed resource columns from the command palette, customize result links and details, and enforce scoped access.
type: how-to
related:
  - panels/command-palette
  - resources/authorization
  - resources/scoping
  - testing/resources
prerequisites:
  - resources
filament: Global search
roadmap: [P12]
---

Let users find records from any panel page through the command palette.

Register the resource first and read [the command palette guide](../panels/command-palette.md). [Authorization](../concepts/authorization.md) explains why search uses both query scope and record access.

## Choose searchable columns

Opt in with typed attributes:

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

`Cmd+K`, `Ctrl+K` and the topbar trigger open the palette. Results appear under the resource navigation label and use its record title. The default destination is permitted View when `view = true`, otherwise permitted Edit. Resources without searchable attributes aren't queried.

## Match related values

A belongs-to relation can contribute a column:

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

The result remains the owning order. A relation from another model or of an unsupported kind fails compilation:

```text
a related column is `(Order::relation, Related::column)`, through a `#[belongs_to]` relation of `Order`
```

## Add useful result details

Return labelled strings and eager-load relations those strings need:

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

Labels may be text or catalog keys resolved in the request locale. The query modification runs after resource scope and search conditions. Format detail dates and amounts for the request yourself; the palette displays supplied strings.

## Change titles and destinations

Override the result hooks:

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

`None` preserves the default URL. A custom destination doesn't bypass the record view/update check. Unsafe schemes drop the result and report the problem. Relative URLs and `http`, `https`, `mailto` and `tel` are accepted.

Add navigation actions beside the result:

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
                .url_with(|customer: &Customer| format!("mailto:{}", customer.email)),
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

These are URL actions. Server actions run from the record workflow under their own checks.

## Bound result groups [#limit-and-order-the-results]

Configure a positive result cap, group order and term splitting:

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

The default limit is ten, the sort position is zero and splitting follows the table. Equal positions retain registration order. Search doesn't count or paginate groups. Search options require searchable attributes:

```text
`global_search_results_limit` tunes the global search, which needs the columns it looks in: `globally_searchable_attributes = [Order::title, (Order::user, User::name)]`
```

A denied `view_any` skips the resource without querying it. Search excludes trash, applies tenant and resource scopes, and searches only columns available to the user. Each result needs record view or update access. Only titles, details and links reach the browser.

Terms include quoted phrases; each must match an accessible searchable column. More than 50 terms are treated as one. Full-text/engine indexes apply when their indexed columns match the accessible search columns; other text searches fall back to the table mode, using Contains for unsupported index coverage.

## Configure request behaviour

Set panel shortcuts and debounce, or disable record search while retaining palette commands:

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

Debounce defaults to 500 milliseconds and can't exceed five seconds. Empty shortcuts fail boot. Requests trim and cap search at 1,000 characters; empty text runs no query. Resources execute four at a time within two seconds; slow groups are omitted and logged. Sixty searches per user per minute are allowed before `429`.

## Include nested records

Declare search attributes on the nested resource:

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

Nested search joins the parent scope and requires parent View. Inaccessible or missing parents exclude their children; links retain the matching parent path.

## Test inclusion and exclusion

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

Use missing-result and missing-group assertions for denied users. A listed record may still be absent from search because its record ability or searchable field access is denied. Slow queries also omit groups; inspect logs before widening access.


## See also

- Reference: [Resource definition](definition.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
