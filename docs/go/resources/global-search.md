---
title: Make records findable from global search
description: Search a resource's columns and your own sources from the command palette, change result titles, links and details, and keep each user's access.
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

A resource joins the search once `GloballySearchableAttributes` returns its columns, as pointers to fields of the resource's probe. Here the customers' list searches names alone, while the palette finds a customer by name or email.

::include[../../../go/examples/shop/docs/resources/global-search/admin/customers.go#resources/global-search/1]{meta='title="admin/customers.go"'}

The palette groups the results under the resource's navigation label, and each shows its record title. A result opens the View page when the policy's `View` allows the user, and else the Edit page, which takes `Update`.

The boot refuses a pointer that isn't one of the probe's fields, an empty list and the tenant's column, which every record of a tenant shares.

## Match related values

`halogen.GlobalSearchRelationship` pairs a relation's field with a text column of the related model, beside the model's own fields. This resource finds an order by its number or by its customer's name.

::include[../../../go/examples/shop/docs/resources/global-search/admin/orders.go#resources/global-search/2]{meta='title="admin/orders.go"'}

The relation is a pointer field such as `&o.Customer`, so a has-many slice doesn't compile. The boot refuses a relation that isn't a belongs-to, and a related column that doesn't hold text, such as the customer's ID:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: GloballySearchableAttributes: global search needs a text column on customer
```

## Add useful result details

`GlobalSearchResultDetailsFunc` puts labelled values under the title, such as the customer and the order's total. It reads the loaded record, so `ModifyGlobalSearchQueryFunc` loads the customer with each order.

::include[../../../go/examples/shop/docs/resources/global-search/details/orders.go#resources/global-search/4]{meta='title="admin/orders.go"'}

The query that the function receives holds the resource's scope and the search's conditions, and its second argument is the typed text. A `halogen.GlobalSearchDetail` holds two strings, a label and a value, which you format and translate yourself.

## Change titles and destinations

These two setters of the orders title a result **Order #10263** and lead it to the list, searched by that number.

::include[../../../go/examples/shop/docs/resources/global-search/titles/orders.go#resources/global-search/5]{meta='title="admin/orders.go"'}

An empty string keeps the default page. The user must still be able to view or update the record. The URL is relative or has the `http`, `https`, `mailto` or `tel` scheme, and Halogen reports any other and leaves the result out.

`GlobalSearchResultActionsFunc` adds links beside each result. **Email** writes to the customer that the search found.

::include[../../../go/examples/shop/docs/resources/global-search/links/customers.go#resources/global-search/6]{meta='title="admin/customers.go"'}

A `halogen.GlobalSearchAction` holds a name, a label, a URL and `OpenURLInNewTab`. Halogen drops a link whose scheme isn't one of the four, and an error from the function fails the search. These are links alone. An action that runs on the server belongs on the record's pages, with its own checks.

## Limit and order the results

A group shows up to ten records. `GlobalSearchResultsLimit` sets another limit of at least one, and `GlobalSearchSort` places the group among the others.

::include[../../../go/examples/shop/docs/resources/global-search/limits/orders.go#resources/global-search/7]{meta='title="admin/orders.go"'}

Three rules order the records of a group, each one settling the ties of the rule before it:

1. A [full-text search](../tables/search.md#fulltext) of the list puts the most relevant records first.
2. An `OrderBy` that `ModifyGlobalSearchQueryFunc` adds comes next.
3. The highest primary key comes first, so the newest records lead where keys grow.

Groups stand by `GlobalSearchSort`, lowest first and zero unless set, and then in the order that the panel registers their resources. A group shows neither a total nor further pages. The boot refuses a limit below one, and every one of these setters on a resource without searchable columns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: set GloballySearchableAttributes before configuring the global search
```

## Know what the search reads

The search runs as the resource's list does, for the user who types:

- A user whom the policy's `ViewAny` refuses gets no group, and no query runs.
- The tenant and the resource's [scope](../../users-and-access/authorization.md#scoping) apply, and records in the trash stay out.
- A column that the table withholds from the user isn't searched, so a match never reveals its value. With none left, the resource has no group.
- A result needs the policy's `View` or `Update` on its record. The browser receives the title, the details and the links, never the record.

The list's [search settings](../tables/search.md) decide how the words match. Every word or quoted phrase must occur in one of the columns, and past 50 of them the input is searched as one piece. The panel's `WithoutSplitGlobalSearchTerms` searches for the whole input in every resource, and a resource's `WithoutSplitGlobalSearchTerms` or `SplitGlobalSearchTerms` overrides the panel for its own group. A full-text search serves the palette when the table's full-text columns are all among the searched ones. Otherwise each term matches as a substring, and so does a table searched by an engine when the user can't see one of its columns.

## Search your own sources

A `halogen.GlobalSearchProvider[models.User]` searches what no resource lists. `Handbook` compares the input with three page titles and returns their addresses.

::include[../../../go/examples/shop/docs/resources/global-search/search/handbook.go#resources/global-search/9]{meta='title="admin/search/handbook.go"'}

Give the panel a value of it with `GlobalSearchProviders`.

::include[../../../go/examples/shop/docs/resources/global-search/admin/panel.go#resources/global-search/10]{meta='title="admin/panel.go"'}

`Results` receives the context, the user and an input that is trimmed, at most 1,000 characters long and never empty. `Label` heads the group in the request's locale. No policy stands before a provider, so check the user yourself where a page is private. A result whose URL, or one of whose links, has a scheme outside the four is dropped and reported.

Providers' groups come after the resources', in the order the panel adds them, and one that finds nothing has no group. The palette searches with a provider alone, too. A plugin adds a provider in its `Register`, on the panel it receives. The boot refuses an ID that isn't in kebab case, two providers with one ID, and a provider in a panel with `WithoutGlobalSearch`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel has two global search providers with the ID "handbook": give each its own
```

## Configure request behavior [#configure-request-behaviour]

This panel searches 300 ms after the last keystroke, and opens the palette with the primary modifier and either `K` or a slash.

::include[../../../go/examples/shop/docs/resources/global-search/palette/panel.go#resources/global-search/11]{meta='title="admin/panel.go"'}

| Limit | Value |
|---|---|
| Pause after typing | 500 ms unless set, and at most five seconds, which the boot checks |
| Shortcuts | `mod+k` unless set, and at least one, which the boot checks |
| Input | The first 1,000 characters, trimmed. A blank input runs no query. |
| Requests | 60 a minute for each user, then `429` |
| Time | Two seconds for the resources and the providers together, four at a time |

A resource or a provider that runs over the time is left out, and the log names it. An error in one fails the whole search.

## Include nested records

Order items [nest under their order](nested-resources.md), and the palette finds them by product name. `ModifyGlobalSearchQueryFunc` loads the product for the title. The search loads the order already, so a detail can name it.

::include[../../../go/examples/shop/docs/resources/global-search/nested/order_items.go#resources/global-search/12]{meta='title="admin/order_items.go"'}

An item is a result when the user reaches its order too: the order is in their tenant and its resource's scope, and the order's policy allows `View`, or `Update` where it sets no `View`. The link holds both keys, as `/admin/orders/10263/order-items/4/edit`.

## Test inclusion and exclusion

This test serves the customers and orders from the first two sections. A member of staff searches for **olivia** and finds both the customer and her order, which leads to its Edit page.

::include[../../../go/examples/shop/docs/resources/global-search/tests/search_test.go#resources/global-search/13]{meta='title="tests/search_test.go"'}

`halogentest.AssertGlobalSearch` checks every group against the contract and returns them. `AssertGlobalSearchResultURL` finds a result of a resource by its full URL.

| To check | Assert with |
|---|---|
| A record that the user may not see | `AssertGlobalSearchResultMissing` |
| A resource that the user may not list | `AssertGlobalSearchGroupMissing` |
| A provider's titles, in order | `AssertGlobalSearchProviderResults(t, groups, "handbook", "Shipping rates")` |

`halogentest.NewFakeGlobalSearchProvider` stands in for a search service: it returns fixed results and records each search, which `AssertSearched` and `AssertNothingSearched` check.

When a record that you expect is missing, look at the column's visibility and the log's timeouts before you change a policy.

## See also

- How-to: [Nest a resource under its parent](nested-resources.md)
- How-to: [Search a table](../tables/search.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test resource pages and writes](../testing/resources.md)
