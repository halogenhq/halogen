---
title: Make records findable from global search
description: Search typed resource columns and your own sources from the command palette, customize result links and details, and enforce scoped access.
type: how-to
related:
  - panels/command-palette
  - users-and-access/authorization
  - testing/resources
prerequisites:
  - resources
filament: Global search
---

The support team can open a customer by their email, or an order by its customer's name, from any page of the panel. They press `Cmd+K` or `Ctrl+K`, or the top bar's button, and type into the [command palette](../../panels/command-palette.md).

## Choose searchable columns

A resource joins the search once `globally_searchable_attributes` lists its columns. Here the customers' list searches names alone, while the palette finds a customer by name or email.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/1]{meta='title="src/admin/resources/customers.rs"'}

The palette groups the results under the resource's navigation label, and each shows its record title. A result opens the View page when the policy has a `view` that allows the user, and the Edit page otherwise.

## Match related values

A pair of a relation and a column of its target searches the related record. This resource finds an order by its number or by its customer's name.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/2]{meta='title="src/admin/resources/orders.rs"'}

The relation must be a `#[belongs_to]` of the resource's model. Any other fails to compile:

```text
a related column is `(Order::relation, Related::column)`, through a `#[belongs_to]` relation of `Order`
```

## Add useful result details

`global_search_result_details` puts labelled values under the title, such as the customer and the order's total. It reads the loaded record, so `modify_global_search_query` loads the customer with each order.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/4]{meta='title="src/admin/resources/orders.rs"'}

The query that the hook receives holds the resource's scope and the search's conditions. A detail pairs a `Label`, words or a catalog's key, with a string that you format yourself.

## Change titles and destinations

These two hooks of `OrderResource` title a result **Order #10263** and lead it to the list, searched by that number.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/5]{meta='title="src/admin/resources/orders.rs"'}

`None` keeps the default page. The user must still be able to view or update the record. The URL is relative or has the `http`, `https`, `mailto` or `tel` scheme. Halogen reports any other and leaves the result out.

`global_search_result_actions` adds links beside each result. **Email** writes to the customer that the search found.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/6]{meta='title="src/admin/resources/customers.rs"'}

These are links alone. An action that runs on the server belongs on the record's pages, with its own checks.

## Limit and order the results

A group shows up to ten records. `global_search_results_limit` sets another limit of at least one, and `global_search_sort` places the group among the others.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/7]{meta='title="src/admin/resources/orders.rs"'}

Three rules order the records of a group, each one settling the ties of the rule before it:

1. A [full-text search](../tables/search.md#fulltext) lists the most relevant records first.
2. An `order_by` that `modify_global_search_query` adds comes next.
3. The highest primary key comes first, so the newest records lead where keys grow.

Groups stand by `global_search_sort`, which is zero unless set, and then in the order that the panel registers their resources. A group shows neither a total nor further pages. Both settings need searchable columns:

```text
`global_search_results_limit` tunes the global search, which needs the columns it looks in: `globally_searchable_attributes = [Order::title, (Order::user, User::name)]`
```

## Know what the search reads

The search runs as the resource's list does, for the user who types:

- A user whom the policy's `view_any` refuses gets no group, and no query runs.
- The tenant and the resource's [scope](../../users-and-access/authorization.md#scoping) apply, and records in the trash stay out.
- A column that the table withholds from the user isn't searched, so a match never reveals its value.
- A result needs the policy's `view` or `update` on its record. The browser receives the title, the details and the links, never the record.

The table's [search settings](../tables/search.md) decide how the words match. Every word or quoted phrase must occur in one of the columns, and past 50 of them the input is searched as one piece. `split_global_search_terms = false` searches for the input as it is, whatever the table does. A full-text index serves the search when its columns are the resource's searchable text columns. With other columns, each term matches as a substring.

## Search your own sources

A `GlobalSearchProvider<User>` searches what no resource lists. `Handbook` compares the input with three article titles and returns their addresses.

::include[../../../rust/examples/shop/src/admin/search/handbook.rs#resources/global-search/9]{meta='title="src/admin/search/handbook.rs"'}

Export `Handbook` from `crate::admin::search`, and give the panel a value of it with `Panel::global_search_provider`.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/10]{meta='title="src/admin/mod.rs"'}

`results` receives the user and an input that is trimmed and never empty. No policy stands before a provider, so check the user yourself where an article is private. Details, links and their schemes follow the rules of a resource's results.

Providers' groups come after the resources', in the order the panel adds them, and one that finds nothing has no group. The palette searches with a provider alone, too. An ID in kebab case that no other provider has, and a panel that keeps its global search, are checked at boot. A plugin adds a provider in its `register`.

## Configure request behaviour

This panel searches 300 ms after the last keystroke, and opens the palette with the primary modifier and either `K` or a slash.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/11]{meta='title="src/admin/mod.rs"'}

| Limit | Value |
|---|---|
| Pause after typing | 500 ms unless set, and at most five seconds, which the boot checks |
| Shortcuts | At least one, which the boot checks |
| Input | The first 1,000 characters, trimmed. A blank input runs no query. |
| Requests | 60 a minute for each user, then `429` |
| Time | Two seconds for the resources, four at a time, and the providers after them |

A resource or a provider that runs over the time is left out, and the log names it. An error in one fails the whole search.

## Include nested records

Order items [nest under their order](nested-resources.md), and the palette finds them by product name. The hook loads the product for the title. The order is loaded already, so a detail can name it.

::include[../../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/12]{meta='title="src/admin/resources/order_items.rs"'}

An item is a result when the user reaches its order too: the order is in their tenant and its resource's scope, and its policy allows `view`, or `update` where orders have no View page. The link holds both keys, as `/admin/orders/10263/order-items/4/edit`.

## Test inclusion and exclusion

This test serves the customers and orders from the first two sections. A member of staff searches for **olivia** and finds both the customer and her order, which leads to its Edit page.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/global_search.rs#resources/global-search/13]{meta='title="tests/global_search.rs"'}

`assert_global_search_result_url` compares the part of the URL that starts at the resource's slug.

| To check | Assert with |
|---|---|
| A record that the user may not see | `assert_global_search_result_missing` |
| A resource that the user may not list | `assert_global_search_group_missing` |
| A provider's titles, in order | `assert_global_search_provider_results("handbook", &["Shipping rates"])` |

`FakeGlobalSearchProvider` stands in for a search service: it returns fixed results and records what it was asked.

When a record that you expect is missing, look at the column's visibility and the log's timeouts before you change a policy.

## See also

- Reference: [Resource definition](definition.md)
- How-to: [Nest a resource under its parent](nested-resources.md)
- How-to: [Search a table](../tables/search.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test resource pages and writes](../testing/resources.md)
