---
title: Make records findable from global search
description: Search typed resource columns and your own sources from the command palette, customize result links and details, and enforce scoped access.
type: how-to
related:
  - panels/command-palette
  - resources/authorization
  - resources/scoping
  - testing/resources
prerequisites:
  - resources
filament: Global search
---

Let users find records, and anything else your application can search, from any panel page through the command palette.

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

`Cmd+K`, `Ctrl+K` and the top bar's trigger open the palette. Results appear under the resource's navigation label, titled with the record's title. A result opens the View page when the resource has one and the user may view the record, and the Edit page otherwise. A resource without searchable attributes isn't queried.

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

The result is still the order. A relation from another model or of an unsupported kind fails compilation:

```text
a related column is `(Order::relation, Related::column)`, through a `#[belongs_to]` relation of `Order`
```

## Add useful result details

Return labelled strings, and eager-load the relations they read:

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

A label is text or a catalog key, worded in the request's locale. The query modification runs after the resource's scope and the search conditions. The palette shows the strings you return, so format dates and amounts for the request yourself.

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

`None` keeps the default URL. A custom destination doesn't skip the record's view or update check. Relative URLs and `http`, `https`, `mailto` and `tel` URLs are accepted; a result whose URL has any other scheme is dropped and the problem reported.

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

These are URL actions. Server actions run from the record's own pages, under their own checks.

## Bound result groups [#limit-and-order-the-results]

Configure a positive result cap, the group's position and term splitting:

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

The default limit is ten, the default position zero, and splitting follows the table. Groups at equal positions keep their registration order. Search doesn't count or paginate a group. The search options need searchable attributes:

```text
`global_search_results_limit` tunes the global search, which needs the columns it looks in: `globally_searchable_attributes = [Order::title, (Order::user, User::name)]`
```

A user denied `view_any` skips the resource without a query. Search excludes trashed records, applies tenant and resource scopes, and searches only the columns the user can see. Each result needs the record's view or update access. Only titles, details and links reach the browser.

Terms include quoted phrases, and each must match an accessible searchable column. More than 50 terms count as one. A full-text or engine index applies when its indexed columns match the accessible search columns; other text searches fall back to the table's mode, and to Contains where the index doesn't cover them.

## Search your own sources

A `GlobalSearchProvider` searches something other than a resource's records, such as the team's handbook or a help center's articles, and the palette shows its results as a group of their own after the resources':

```rust,standalone_crate {title="src/admin/search/handbook.rs"}
# use app::*;
use halogen::custom::BoxFuture;
use halogen::global_search::GlobalSearchProvider;
use halogen::i18n::Label;
use halogen::schema::GlobalSearchResult;

use crate::models::User;

/// The pages of the team's handbook, which lives on its own site.
pub struct Handbook;

const PAGES: [(&str, &str); 3] = [
    ("Packing fragile orders", "https://handbook.example.com/packing"),
    ("Refunds and returns", "https://handbook.example.com/refunds"),
    ("Shipping rates", "https://handbook.example.com/shipping"),
];

impl GlobalSearchProvider<User> for Handbook {
    fn id(&self) -> &'static str {
        "handbook"
    }

    fn label(&self) -> Label {
        "Handbook".into()
    }

    fn results<'a>(
        &'a self,
        _user: &'a User,
        search: &'a str,
    ) -> BoxFuture<'a, Vec<GlobalSearchResult>> {
        let search = search.to_lowercase();
        Box::pin(async move {
            Ok(PAGES
                .iter()
                .filter(|(title, _)| title.to_lowercase().contains(&search))
                .map(|(title, url)| GlobalSearchResult {
                    title: (*title).to_owned(),
                    url: (*url).to_owned(),
                    ..GlobalSearchResult::default()
                })
                .collect())
        })
    }
}
# fn main() {}
```

Add it to the panel with `Panel::global_search_provider`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod search {
#     use halogen::custom::BoxFuture;
#     use halogen::global_search::GlobalSearchProvider;
#     use halogen::i18n::Label;
#     use halogen::schema::GlobalSearchResult;
#     use app::models::User;
#     pub struct Handbook;
#     impl GlobalSearchProvider<User> for Handbook {
#         fn id(&self) -> &'static str {
#             "handbook"
#         }
#         fn label(&self) -> Label {
#             "Handbook".into()
#         }
#         fn results<'a>(
#             &'a self,
#             _user: &'a User,
#             _search: &'a str,
#         ) -> BoxFuture<'a, Vec<GlobalSearchResult>> {
#             Box::pin(async { Ok(Vec::new()) })
#         }
#     }
# }
use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;
use crate::search::Handbook;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).global_search_provider(Handbook)
}
# fn main() {}
```

`results` receives the trimmed search, never empty. The provider decides what the user may find, as a policy does for a resource's records. A result carries a title, a URL and optional details and URL actions, under the same scheme rules as a resource's: a result with an unsafe link is dropped and reported. Providers' groups follow the resources' in the order the panel added them, and a provider that finds nothing has no group.

The palette searches with a provider even when no resource is searchable. A provider's ID is kebab case and unique among the panel's providers, and the panel needs its global search: anything else fails boot. A plugin crate adds its provider the same way, from its `register`.

## Configure request behaviour

Set the panel's shortcuts and debounce, or turn record search off while keeping the palette's commands:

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

Debounce defaults to 500 milliseconds and can't exceed five seconds. An empty list of shortcuts fails boot. A request's search is trimmed and capped at 1,000 characters, and an empty one runs no query. Resources run four at a time, then providers, within one budget of two seconds; a slow group is left out and logged, and an error fails the search. A user may search sixty times a minute before getting `429`.

## Include nested records

Declare searchable attributes on a [nested resource](nested-resources.md) as on any other:

```rust,standalone_crate {title="src/admin/resources/order_items.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::i18n::Label;
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::admin::resources::OrderResource;
use crate::models::{OrderItem, OrderItemPolicy, Product};

#[halogen::resource(
    model = OrderItem,
    policy = OrderItemPolicy,
    parent = OrderResource,
    parent_relationship = OrderItem::order,
    navigation_label = "Items",
    globally_searchable_attributes = [(OrderItem::product, Product::name)]
)]
impl OrderItemResource {
    fn modify_global_search_query(
        query: Builder<OrderItem>,
        _search: &str,
    ) -> Builder<OrderItem> {
        query.with(OrderItem::product)
    }

    fn global_search_result_title(item: &OrderItem) -> String {
        item.product.name.clone()
    }

    fn global_search_result_details(item: &OrderItem) -> Vec<(Label, String)> {
        vec![("Order".into(), format!("#{}", item.order.number))]
    }

    fn form(form: Form<OrderItem>) -> Form<OrderItem> {
        form.components((TextInput::new(OrderItem::quantity).required().min_value(1),))
    }

    fn table(table: Table<OrderItem>) -> Table<OrderItem> {
        table.columns((
            TextColumn::relationship(OrderItem::product, Product::name).label("Product"),
        ))
    }
}
# fn main() {}
```

The search finds the records under the parent records that the user reaches through the parent's resource, the panel's resource of the parent model, in its tenant and query scope. A result's parent must pass the check that every nested page makes: the parent's policy lets the user view it, or update it when the parent's resource has no View page. A record whose parent fails it is left out, and the child's own view or update check follows, as for any result.

The search loads each result's parent record, so the details read it without another query, and the result links under it, as in `/admin/orders/10263/order-items/4/edit`.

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

Use the missing-result and missing-group assertions for denied users. A listed record may still be absent from search when its record ability or a searchable column's visibility is denied, and slow queries also leave groups out, so read the logs before widening access. The URL assertion compares the end of the result's link, from the resource's slug on, so it checks a nested record's page without its parent's part; read the group's results to check the parent's. `assert_global_search_provider_results("handbook", &["Shipping rates"])` checks a provider's group by its titles, and a plugin's tests stand in for a provider with `FakeGlobalSearchProvider`, which answers with fixed results and records each search.

## See also

- Reference: [Resource definition](definition.md)
- How-to: [Nest a resource under its parent](nested-resources.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
