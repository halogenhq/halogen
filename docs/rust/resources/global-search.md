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

Let the team find a customer by email or an order by customer name from any page. Open the [command palette](../panels/command-palette.md) with `Cmd+K`, `Ctrl+K` or the top bar button.

## Choose searchable columns

On the registered customer resource, list both columns in `globally_searchable_attributes`. The table itself searches only the name.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/1]{meta='title="src/admin/resources/customers.rs"'}

Results use the navigation label as their group and the record title as their link text. When the policy has a `view`, the link opens the View page for the users it allows, and otherwise Edit. Search skips resources without declared search attributes.

## Match related values

Pair `Order::customer` with `Customer::name` alongside the order number. A match on either returns the order.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/2]{meta='title="src/admin/resources/orders.rs"'}

Use a belongs-to relation on the resource model. A different relation kind or owner gives this diagnostic.

```text
a related column is `(Order::relation, Related::column)`, through a `#[belongs_to]` relation of `Order`
```

## Add useful result details

Show the customer and dollar total under the order number. In `modify_global_search_query`, load the customer so `global_search_result_details` can read the name.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/4]{meta='title="src/admin/resources/orders.rs"'}

The query hook receives the scoped builder after search conditions. Each detail pairs a `Label` with a formatted string. Halogen translates catalog keys in the request locale. Format amounts and dates before returning them.

## Change titles and destinations

Add these methods to `OrderResource` to prefix each number with **Order #** and open the list searched by number.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/5]{meta='title="src/admin/resources/orders.rs"'}

Return `None` for the default destination. A custom link still requires record access. Use a relative URL or the `http`, `https`, `mailto` or `tel` scheme. Halogen drops and reports a result with an unsafe URL.

For a second destination beside a customer, return a `Vec<UrlAction<Customer>>`. **Email** uses the matched customer's address.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/6]{meta='title="src/admin/resources/customers.rs"'}

These actions navigate. Run server actions on the record's pages under their own checks.

## Bound result groups [#limit-and-order-the-results]

Set `global_search_results_limit` to five for orders and give the group sort position one.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/7]{meta='title="src/admin/resources/orders.rs"'}

The limit must be positive and defaults to ten. A full-text search ranks the matches first. The order that `modify_global_search_query` adds comes next, and the highest keys come first among the rest.

Positions default to zero. Ties follow registration order. Groups have neither a total count nor pagination. Search options require attributes.

```text
`global_search_results_limit` tunes the global search, which needs the columns it looks in: `globally_searchable_attributes = [Order::title, (Order::user, User::name)]`
```

Halogen checks [access](../concepts/authorization.md) before querying. A denied `view_any` skips the group. Tenant and resource scopes apply, trash stays out and only visible columns participate. Each match also needs View or Edit access. The browser receives titles, details and links.

Term splitting follows the table. Each term, including a quoted phrase, must match a searchable column. More than 50 terms count as one. Search uses the table's mode. If an index doesn't cover the accessible columns as a set, text matching falls back to Contains.

## Search your own sources

Implement `GlobalSearchProvider<User>` to search outside resource tables. `Handbook` matches a lowercase search against three article titles and returns their titles and URLs.

::include[../../../rust/examples/shop/src/admin/search/handbook.rs#resources/global-search/9]{meta='title="src/admin/search/handbook.rs"'}

Export `Handbook` from `crate::admin::search` and register the value with `Panel::global_search_provider`.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/10]{meta='title="src/admin/mod.rs"'}

`results` receives the user and a trimmed, nonempty search. Check access yourself for private articles. Each result can include details and URL actions under the same link rules as resource results.

Provider groups follow resource groups in registration order. Empty groups disappear. A provider works even without searchable resources. Boot requires global search and a unique kebab-case provider ID. Plugins can register providers in `register`.

## Configure request behaviour

This panel waits 300 milliseconds after typing and accepts the primary modifier with either K or slash.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/11]{meta='title="src/admin/mod.rs"'}

The default delay is 500 milliseconds. Boot rejects delays above five seconds and empty shortcut lists. A trimmed search holds up to 1,000 characters. Blank searches run no query. After 60 requests per user per minute, the server returns `429`.

Resources run four at a time, followed by providers. They share two seconds. Halogen logs and omits slow groups. An error fails the search.

## Include nested records

Search [order items](nested-resources.md) by product name. The query loads the product for the title. Halogen loads the parent order, so the detail can read its number.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/12]{meta='title="src/admin/resources/order_items.rs"'}

The order must be in the parent's tenant and query scope. Its policy must allow View, or Update if the parent has no View page. The item's own check follows. The link includes both keys, as in `/admin/orders/10263/order-items/4/edit`.

## Test inclusion and exclusion

Register the customer and order declarations above with their search attributes and default links. This test creates a customer and order, searches as staff and checks both the customer ID and the order's Edit URL.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/global_search.rs#resources/global-search/13]{meta='title="tests/global_search.rs"'}

For denied access, assert that the result or group is missing. Check visibility and timeout logs before changing a policy. The URL assertion compares the suffix starting at the resource slug. Inspect the group's results to check a nested parent path too.

Use `assert_global_search_provider_results("handbook", &["Shipping rates"])` for provider titles. `FakeGlobalSearchProvider` records searches and returns fixed results.

## See also

- Reference: [Resource definition](definition.md)
- How-to: [Nest a resource under its parent](nested-resources.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
