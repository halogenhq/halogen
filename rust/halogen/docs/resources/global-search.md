# Global Search

Let your team find a record from any page by typing part of its name in the command palette.

## Introduction

Global search finds a record from any page of the panel. Your team opens the [command palette](../panels/command-palette.md) with `Cmd+K` or `Ctrl+K`, types part of a customer's name and opens the customer. The results are grouped by resource.

If `make:halogen-resource` finds a text column that names the records, the resource it writes searches that column. For any other resource, choose the columns to search, using `globally_searchable_attributes`:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name,
    globally_searchable_attributes = [Customer::name, Customer::email]
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name).searchable()])
    }
}
```

Each result shows the record's title, which comes from `record_title_attribute`. It opens the page that the record's row in the list opens: the Edit page, or the View page if the user may only view the record. If a resource has neither page, its records are results once you give them [a link of your own](#changing-the-title-and-link).

Users only find records they could reach from the list. They need permission to list the resource, and to view or update the record. The [resource's scope](../users/authorization.md) applies too.

## Choosing what to search

### Searching a related record

Your team may know the customer's name but not the order number. To search a column of a related record, pair the relationship with the column:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{SelectFilter, Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns([TextColumn::new(Order::number).searchable()])
            .filters([SelectFilter::relationship(Order::customer, Customer::name)])
    }
}
```

Typing "Olivia" then finds both the customer and her orders. This only works for a `belongs_to` relationship.

If the table hides a column from some users, global search doesn't look in that column for them. Otherwise, a search could reveal the hidden value.

### Matching the whole phrase

By default, Halogen splits the search into words, and a record must match every word. "headphones black" finds "Black wireless headphones". The words may even match different columns. The other [search settings](../tables/searching.md) of the table apply here too.

If the exact phrase matters, turn this off using `split_global_search_terms = false`:

```rs title="src/admin/resources/products.rs"
#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name,
    globally_searchable_attributes = [Product::name, Product::sku],
    split_global_search_terms = false
)]
```

To change the default for every resource, call `without_split_global_search_terms` on the panel. A resource can turn splitting back on using `split_global_search_terms = true`.

## Changing the results

### Adding details

Two orders can look alike in a list of numbers. You may show a few values below each title using the `global_search_result_details` method. If a value comes from a relationship, load it with the results in `modify_global_search_query`:

```rs title="src/admin/resources/orders.rs"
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
```

:::warning
Everyone who finds the order sees these details. Leave out a value that only some of them may read.
:::

### Changing the title and link

You may build the title yourself using `global_search_result_title`, and open another page using `global_search_result_url`. In this example, an order opens in the filtered list, where your team has the row's buttons:

```rs title="src/admin/resources/orders.rs"
fn global_search_result_title(order: &Order) -> String {
    format!("Order #{}", order.number)
}

/// An order opens on the list, searched by its number, beside its row's actions.
fn global_search_result_url(order: &Order) -> Option<String> {
    Some(format!("/admin/orders?search={}", order.number))
}
```

If you return no link for a record, its result opens the record's own page. A record without a page is then left out.

A link must use `http`, `https`, `mailto` or `tel`, or be a path in your application. Any other kind could run code in the browser, so Halogen drops the result.

### Adding more links

You may offer other links beside a result using the `global_search_result_actions` method. This example writes to the customer, or opens their orders in another tab with the customer filter [from above](#searching-a-related-record):

```rs title="src/admin/resources/customers.rs"
fn global_search_result_actions() -> Vec<UrlAction<Customer>> {
    vec![
        UrlAction::new("Email")
            .url_with(|customer: &Customer| format!("mailto:{}", customer.email)),
        UrlAction::new("Orders")
            .url_with(|customer: &Customer| {
                format!("/admin/orders?filter[customer]={}", customer.id)
            })
            .open_url_in_new_tab(),
    ]
}
```

`UrlAction::new` takes the link's text, and `url_with` builds its address from the record. Use `open_url_in_new_tab` to keep the current page open. To hide a link for some records, return `false` from `visible_with`. To check the user, pass a policy ability that takes no record to `visible_for`.

If a link's address isn't allowed, Halogen drops that link and keeps the result.

### Limiting and ordering the results

By default, each resource shows up to ten results. You may change this using `global_search_results_limit`, which takes at least one. To order the groups, use `global_search_sort`. Smaller numbers come first:

```rs title="src/admin/resources/orders.rs"
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)],
    global_search_results_limit = 5,
    global_search_sort = 1
)]
```

### Finding the closest record first

By default, the records with the highest primary keys come first inside a group. In a [full-text search](../tables/searching.md), the best matches come before them. If your team types whole order numbers, put the closest records first using `rank_global_search_results`:

```rs title="src/admin/resources/orders.rs"
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)],
    rank_global_search_results
)]
```

For the search "INV-10", the group then has this order:

1. A record that has exactly "INV-10" in one of the searched columns.
2. A record with a searched column that starts with it, such as "INV-1042".
3. The other matches.

To find the closest records, the database compares every match of the search, so a common word takes longer in a large table.

If you sort the query yourself in `modify_global_search_query`, your order comes before the closest match.

:::warning
To compare the matches, the database reads all of them. Without this option, it stops once the group is full. The larger the table and the shorter the search, the longer it takes: a single letter matches almost every record. On PostgreSQL, add a [trigram index](../tables/searching.md#trigram) to each searched column. It helps most with longer searches.
:::

### Opening every match in the list

If a resource has more matches than its limit, its group ends with a link such as **All results in Customers**. It opens the list with the same search.

The list must show the same records as the search, so the link only appears if the list:

- searches the same columns, without a search function of your own.
- splits the search into words the same way.
- has no tabs, or has a tab that keeps every record. The link opens that tab.

If the table has [filters with a default](../tables/filters.md#setting-default-values), the link opens the list without them. A [nested resource](nested-resources.md) has no link, because its list shows the records of one parent.

## Including nested records

Global search also finds the records of a [nested resource](nested-resources.md), so your team doesn't have to open the parent first. Name the parent in the details, since "Desk lamp" alone doesn't say which order it's in:

```rs title="src/admin/resources/order_items.rs"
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
impl halogen::ResourceHooks for OrderItemResource {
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
        form.components([TextInput::new(OrderItem::quantity).required().min_value(1)])
    }

    fn table(table: Table<OrderItem>) -> Table<OrderItem> {
        table.columns([TextColumn::relationship(OrderItem::product, Product::name)
            .label("Product")])
    }
}
```

Users only find an item if they can reach its order. The link opens the item under that order.

## Searching your own sources

You may add results that don't come from a resource, such as the pages of your team's handbook. Write a `GlobalSearchProvider` that names the group and returns its results in order:

```rs title="src/admin/search/handbook.rs"
use halogen::custom::BoxFuture;
use halogen::global_search::GlobalSearchProvider;
use halogen::i18n::Label;
use halogen::schema::GlobalSearchResult;

use crate::models::User;

/// The pages of the team's handbook, which lives on its own site.
pub struct Handbook;

const PAGES: [(&str, &str); 3] = [
    (
        "Packing fragile orders",
        "https://handbook.example.com/packing",
    ),
    (
        "Refunds and returns",
        "https://handbook.example.com/refunds",
    ),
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
```

The `id` must be unique in the panel and written in kebab case. Add the provider to the panel using the `global_search_provider` method:

```rs title="src/admin/mod.rs"
.global_search_provider(Handbook)
```

:::warning
Halogen can't check who may read a provider's results. If some are private, check the user before you return them.
:::

If a result or one of its links has an address that isn't allowed, Halogen drops the whole result and reports it.

These groups come after those of the resources. A search has two seconds in total. If a source takes longer, Halogen leaves out its group and writes a line to the log.

## Configuring the palette's search

The palette waits half a second after the last key before it searches. You may change this using `global_search_debounce`, up to five seconds. You may also choose the shortcuts that open the palette using `global_search_key_bindings`:

```rs title="src/admin/mod.rs"
.global_search_debounce(Duration::from_millis(300))
.global_search_key_bindings([
    KeyBinding::primary(Key::K),
    KeyBinding::primary(Key::Slash),
])
```

`primary` is `Cmd` on a Mac and `Ctrl` elsewhere. Your list replaces the default shortcut and needs at least one entry.

Halogen searches for the first 1,000 characters. Each user may send 60 searches per minute.

### Turning search off

If the palette should only list pages and commands, turn off the search for records using the `without_global_search` method:

```rs title="src/admin/mod.rs"
.without_global_search()
```

A panel with a provider needs its search. If you keep both calls, the panel doesn't start.

## Testing global search

A test can check that a member of the team finds a record and that its link is right:

```rs title="tests/global_search.rs"
use app::models::{Customer, Order, User};
use app::policies::AdminPolicy;
use halogen::testing::prelude::*;
use halogen::{Panel, ResourcePage};
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use resources_data::global_search::choose_searchable_columns::CustomerResource;
use resources_data::global_search::match_related_values::OrderResource;

/// The shop's panel with the page's customers and orders, which the global search
/// finds.
/// Shop's `create_with` serves this panel in place of the shop's own. A test of the
/// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
fn with_global_search() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<CustomerResource>()
        .resource::<OrderResource>();
    app::testing::create_with(panel)
}

#[laravel::test(app = with_global_search)]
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

If some records are private, also test that a user without access doesn't find them.

## Available methods

These methods decide what the palette finds and how it shows each result.

| Option | Method | Does |
|---|---|---|
| Columns | `globally_searchable_attributes` | Choose the columns to search. |
| Related columns | `(relationship, column)` | Search a column of a related record. |
| Words | `split_global_search_terms` | Match each word or the whole phrase. |
| Query | `modify_global_search_query` | Load relationships or change the order. |
| Title | `global_search_result_title` | Build the title of a result. |
| Details | `global_search_result_details` | Show values below the title. |
| Link | `global_search_result_url` | Open another page. |
| More links | `global_search_result_actions` | Offer links beside the result. |
| One link | `UrlAction::new`, `url_with`, `open_url_in_new_tab` | Set a link's text, address and tab. |
| Hidden link | `visible_with`, `visible_for` | Show a link for some records or users. |
| Limit | `global_search_results_limit` | Change the number of results. |
| Closest first | `rank_global_search_results` | Put exact matches first. |
| Order | `global_search_sort` | Order the groups. |
| Own source | `global_search_provider` | Add results from outside the resources. |
| Delay | `global_search_debounce` | Change the wait after typing. |
| Shortcuts | `global_search_key_bindings` | Choose the keys that open the palette. |
| Off | `without_global_search` | Stop the palette from searching records. |
