---
title: Global Search
description: Let your team find a record from any page by typing part of its name in the command palette.
type: how-to
related:
  - panels/command-palette
  - tables/searching
  - resources/labels-and-urls
  - resources/nested-resources
filament: getGloballySearchableAttributes
---

## Introduction

Global search finds a record from any page of the panel. Your team opens the [command palette](../panels/command-palette.md) with `Cmd+K` or `Ctrl+K`, types part of a customer's name and opens the customer. The matches are grouped by resource.

A resource takes part once you choose the columns to search. Use :rust[`globally_searchable_attributes`]:go[`GloballySearchableAttributes`]:php[the `globalSearch` method]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/admin/customers.go#resources/global-search/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/CustomerResource.php#resources/global-search/1]{meta='title="app/Admin/CustomerResource.php"'}

Each result shows the record's title, which comes from :rust[`record_title_attribute`]:go[`RecordTitleAttribute`]:php[`recordTitle`]. It opens the View page if the user may view the record. If they may only update it, it opens the Edit page.

A user only finds records they could reach from the list. They need permission to list the resource, and to view or update the record itself. If they may do neither, the record is left out. The resource's scope applies too.

## Choosing what to search

### Searching a related record

Your team may know the customer's name but not the order number. To search a column of a related record, :rust[pair the relationship with the column]:go[use `GlobalSearchRelationship`]:php[name it through the relationship]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/admin/orders.go#resources/global-search/2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/OrderResource.php#resources/global-search/2]{meta='title="app/Admin/OrderResource.php"'}

Typing "Olivia" then finds both the customer and her orders. This works for a `belongs_to` relationship. :go[The related column must hold text.]

If the table hides a column from some users, global search doesn't look in that column for them. Otherwise, a search could reveal the hidden value.

### Matching the whole phrase

The search follows the [table's search settings](../tables/searching.md). By default, Halogen splits the text into words, and a record must match every word. "headphones black" finds "Black wireless headphones". The words may even match different columns.

If the exact phrase matters, turn this off using :rust[`split_global_search_terms = false`]:go[`WithoutSplitGlobalSearchTerms`]:php[`withoutSplitTerms`]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/whole-phrase]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/limits/orders.go#resources/global-search/whole-phrase]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Phrase/ProductResource.php#resources/global-search/whole-phrase]{meta='title="app/Admin/ProductResource.php"'}

You may call :rust[`without_split_global_search_terms`]:go[`WithoutSplitGlobalSearchTerms`]:php[`withoutSplitGlobalSearchTerms`] on the panel to change the default for every resource. A resource can turn splitting back on using :rust[`split_global_search_terms = true`]:go[`SplitGlobalSearchTerms`]:php[`splitTerms`].

## Changing the results

### Adding details

Two orders can look alike in a list of numbers. You may show a few values below each title using :rust[`global_search_result_details`]:go[`GlobalSearchResultDetailsFunc`]:php[`detailsUsing`]. If a value comes from a relationship, load it with the results in :rust[`modify_global_search_query`]:go[`ModifyGlobalSearchQueryFunc`]:php[`queryUsing`]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/details/orders.go#resources/global-search/4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Details/OrderResource.php#resources/global-search/4]{meta='title="app/Admin/OrderResource.php"'}

:::warning
Everyone who finds the order sees these details. Leave out a value that only some of them may read.
:::

### Changing the title and link

You may build the title yourself using :rust[`global_search_result_title`]:go[`GlobalSearchResultTitleFunc`]:php[`titleUsing`]. You may also open another page using :rust[`global_search_result_url`]:go[`GlobalSearchResultURLFunc`]:php[`urlUsing`]. In this example, an order opens on the filtered list, where your team has the row's buttons:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/titles/orders.go#resources/global-search/5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Titles/OrderResource.php#resources/global-search/5]{meta='title="app/Admin/OrderResource.php"'}

A link must use `http`, `https`, `mailto` or `tel`, or be a path in your application. Any other kind of link could run code in the browser, so Halogen drops the result.

### Adding more links

You may offer other links beside a result using :rust[`global_search_result_actions`]:go[`GlobalSearchResultActionsFunc`]:php[`actions`]. This example writes to the customer or opens their orders in another tab. The second link sets the customer filter that the Orders list [has above](#searching-a-related-record):

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/6]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/links/customers.go#resources/global-search/6]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Links/CustomerResource.php#resources/global-search/6]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
`UrlAction::new` takes the link's text, and `url_with` builds its address from the record. Use `open_url_in_new_tab` to keep the current page open. To hide a link for some records, return `false` from `visible_with`. To check the user, pass a policy ability that takes no record to `visible_for`.
:::

:::go
Each link needs a name, a label and a URL. Set `OpenURLInNewTab` to keep the current page open. If a user may not follow a link, leave it out of the slice.
:::

:::php
`UrlAction::make` takes the link's text, and `urlUsing` builds its address from the record. Use `openUrlInNewTab` to keep the current page open. To hide a link for some records, return `false` from `visibleUsing`. To check the user, pass an ability of the policy to `visibleFor`.
:::

If a link's address isn't allowed, Halogen drops that link and keeps the result.

### Limiting and ordering the results

By default, each resource shows up to ten results. You may change the number using :rust[`global_search_results_limit`]:go[`GlobalSearchResultsLimit`]:php[`limit`]. You may also order the groups using :rust[`global_search_sort`]:go[`GlobalSearchSort`]:php[`sort`], where smaller numbers come first. The limit must be at least one:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/limits/orders.go#resources/global-search/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Limits/OrderResource.php#resources/global-search/7]{meta='title="app/Admin/OrderResource.php"'}

Inside a group, :rust[a full-text search puts the closest matches first. After that comes]:go[a full-text search puts the closest matches first. After that comes]:php[the first thing that counts is] the order you set in :rust[`modify_global_search_query`]:go[`ModifyGlobalSearchQueryFunc`]:php[`queryUsing`], and then the highest primary keys.

## Including nested records [#include-nested-records]

The list of a [nested resource](nested-resources.md) is under each parent. Global search lets your team find an item without opening its order first. Name the parent in the details, since "Desk lamp" alone doesn't say which order it's in:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/12]{meta='title="src/admin/resources/order_items.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/nested/order_items.go#resources/global-search/12]{meta='title="admin/order_items.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/OrderItemResource.php#resources/global-search/12]{meta='title="app/Admin/OrderItemResource.php"'}

A user only finds an item if they can reach its order. The link opens the item under that order.

## Searching your own sources

You may add results that don't come from a resource, such as the pages of your team's handbook. Write a `GlobalSearchProvider` that names the group and returns its results in order:

::include[../../rust/examples/shop/src/admin/search/handbook.rs#resources/global-search/9]{meta='title="src/admin/search/handbook.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/search/handbook.go#resources/global-search/9]{meta='title="admin/search/handbook.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Handbook.php#resources/global-search/9]{meta='title="app/Search/Handbook.php"'}

The :rust[`id`]:go[`ID`]:php[`id`] must be unique in the panel and written in kebab case. Add the provider to the panel using :rust[`global_search_provider`]:go[`GlobalSearchProviders`]:php[`globalSearchProviders`]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/10]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/admin/panel.go#resources/global-search/10]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Snippets.php#resources/global-search/10]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::warning
Halogen can't check who may read a provider's results. If some are private, check the user before you return them.
:::

If a result or one of its links has an address that isn't allowed, Halogen drops the whole result and reports it.

These groups come after those of the resources. A search has two seconds in total. :rust[If a source takes longer, Halogen leaves out its group and writes a line to the log.]:go[If a source takes longer, Halogen leaves out its group and writes a line to the log.]:php[Halogen asks one source after another. Once the time is up, it leaves out those that it hasn't asked yet and writes a line to the log.]

## Configuring the palette's search

The palette waits half a second after the last key before it searches. You may change this using :rust[`global_search_debounce`]:go[`GlobalSearchDebounce`]:php[`globalSearchDebounce`, in milliseconds], up to five seconds. You may also choose the shortcuts that open it using :rust[`global_search_key_bindings`]:go[`GlobalSearchKeyBindings`]:php[`globalSearchKeyBindings`]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/11]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/palette/panel.go#resources/global-search/11]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Snippets.php#resources/global-search/11]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[`primary` is `Cmd` on a Mac and `Ctrl` elsewhere.]:go[`mod` is `Cmd` on a Mac and `Ctrl` elsewhere.]:php[`primary` is `Cmd` on a Mac and `Ctrl` elsewhere.] The list replaces the default shortcut and needs at least one entry.

Halogen searches the first 1,000 characters and ignores an empty search. Each user may send 60 searches per minute.

### Turning search off

If the palette should only list pages and commands, turn off the search for records using :rust[`without_global_search`]:go[`WithoutGlobalSearch`]:php[`withoutGlobalSearch`]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/off]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/palette/panel.go#resources/global-search/off]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Snippets.php#resources/global-search/off]{meta='title="app/Providers/AdminPanelProvider.php"'}

A panel with a provider needs its search. If you keep both calls, :rust[the panel doesn't start]:go[the panel doesn't start]:php[`assertPanelBoots` fails].

## Testing global search

A test can check that a member of the team finds a record and that its link is right:

::include[../../rust/examples/shop/docs/resources-data/tests/samples/global_search.rs#resources/global-search/13]{meta='title="tests/global_search.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/tests/search_test.go#resources/global-search/13]{meta='title="tests/search_test.go"'}

::include[../../php/examples/shop/tests/Samples/GlobalSearchTest.php#resources/global-search/13]{meta='title="tests/Feature/GlobalSearchTest.php"'}

If some records are private, also test that a user without access doesn't find them.

## Available methods

These methods decide what the palette finds and how it shows each result.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Columns | `globally_searchable_attributes` | `GloballySearchableAttributes` | `globalSearch`, `GlobalSearch::make` | Choose the columns to search. |
| Related columns | `(relationship, column)` | `GlobalSearchRelationship` | `$order->customer->name` | Search a column of a related record. |
| Words | `split_global_search_terms` | `SplitGlobalSearchTerms`, `WithoutSplitGlobalSearchTerms` | `splitTerms`, `withoutSplitTerms`, `withoutSplitGlobalSearchTerms` | Match each word or the whole phrase. |
| Query | `modify_global_search_query` | `ModifyGlobalSearchQueryFunc` | `queryUsing` | Load relationships or change the order. |
| Title | `global_search_result_title` | `GlobalSearchResultTitleFunc` | `titleUsing` | Build the title of a result. |
| Details | `global_search_result_details` | `GlobalSearchResultDetailsFunc` | `detailsUsing` | Show values below the title. |
| Link | `global_search_result_url` | `GlobalSearchResultURLFunc` | `urlUsing` | Open another page. |
| More links | `global_search_result_actions` | `GlobalSearchResultActionsFunc` | `actions` | Offer links beside the result. |
| One link | `UrlAction::new`, `url_with`, `open_url_in_new_tab` | `GlobalSearchAction` | `UrlAction::make`, `urlUsing`, `openUrlInNewTab` | Set a link's text, address and tab. |
| Hidden link | `visible_with`, `visible_for` | Leave it out of the slice | `visibleUsing`, `visibleFor` | Show a link for some records or users. |
| Limit | `global_search_results_limit` | `GlobalSearchResultsLimit` | `limit` | Change the number of results. |
| Order | `global_search_sort` | `GlobalSearchSort` | `sort` | Order the groups. |
| Own source | `global_search_provider` | `GlobalSearchProviders` | `globalSearchProviders` | Add results from outside the resources. |
| Delay | `global_search_debounce` | `GlobalSearchDebounce` | `globalSearchDebounce` | Change the wait after typing. |
| Shortcuts | `global_search_key_bindings` | `GlobalSearchKeyBindings` | `globalSearchKeyBindings` | Choose the keys that open the palette. |
| Off | `without_global_search` | `WithoutGlobalSearch` | `withoutGlobalSearch` | Stop the palette from searching records. |
