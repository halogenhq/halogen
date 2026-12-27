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

Global search finds a record from any page of the panel. Your team opens the [command palette](../panels/command-palette.md) with `Cmd+K` or `Ctrl+K`, types part of a customer's name and opens the customer. The results are grouped by resource.

If `make:halogen-resource` finds a text column that names the records, the resource it writes searches that column. For any other resource, choose the columns to search, using :rust[`globally_searchable_attributes`]:go[`GloballySearchableAttributes`]:php[the `globalSearch` method]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/admin/customers.go#resources/global-search/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/CustomerResource.php#resources/global-search/1]{meta='title="app/Admin/CustomerResource.php"'}

Each result shows the record's title, which comes from :rust[`record_title_attribute`]:go[`RecordTitleAttribute`]:php[`recordTitle`]. It opens the page that the record's row in the list opens: the Edit page, or the View page if the user may only view the record. If a resource has neither page, its records are results once you give them [a link of your own](#changing-the-title-and-link).

Users only find records they could reach from the list. They need permission to list the resource, and to view or update the record. The [resource's scope](../users/authorization.md) applies too.

## Choosing what to search

### Searching a related record

Your team may know the customer's name but not the order number. To search a column of a related record, :rust[pair the relationship with the column]:go[point at it through the relationship]:php[name it through the relationship]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/admin/orders.go#resources/global-search/2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/OrderResource.php#resources/global-search/2]{meta='title="app/Admin/OrderResource.php"'}

Typing "Olivia" then finds both the customer and her orders. This only works for a `belongs_to` relationship. :go[The related column must hold text.]

If the table hides a column from some users, global search doesn't look in that column for them. Otherwise, a search could reveal the hidden value.

### Matching the whole phrase

By default, Halogen splits the search into words, and a record must match every word. "headphones black" finds "Black wireless headphones". The words may even match different columns. The other [search settings](../tables/searching.md) of the table apply here too.

If the exact phrase matters, turn this off using :rust[`split_global_search_terms = false`]:go[`WithoutSplitGlobalSearchTerms`]:php[`withoutSplitTerms`]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/whole-phrase]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/limits/orders.go#resources/global-search/whole-phrase]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Phrase/ProductResource.php#resources/global-search/whole-phrase]{meta='title="app/Admin/ProductResource.php"'}

To change the default for every resource, call :rust[`without_split_global_search_terms`]:go[`WithoutSplitGlobalSearchTerms`]:php[`withoutSplitGlobalSearchTerms`] on the panel. A resource can turn splitting back on using :rust[`split_global_search_terms = true`]:go[`SplitGlobalSearchTerms`]:php[`splitTerms`].

## Changing the results

### Adding details

Two orders can look alike in a list of numbers. You may show a few values below each title using the :rust[`global_search_result_details`]:go[`GlobalSearchResultDetailsFunc`]:php[`detailsUsing`] method. If a value comes from a relationship, load it with the results in :rust[`modify_global_search_query`]:go[`ModifyGlobalSearchQueryFunc`]:php[`queryUsing`]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/details/orders.go#resources/global-search/4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Details/OrderResource.php#resources/global-search/4]{meta='title="app/Admin/OrderResource.php"'}

:::warning
Everyone who finds the order sees these details. Leave out a value that only some of them may read.
:::

### Changing the title and link

You may build the title yourself using :rust[`global_search_result_title`]:go[`GlobalSearchResultTitleFunc`]:php[`titleUsing`], and open another page using :rust[`global_search_result_url`]:go[`GlobalSearchResultURLFunc`]:php[`urlUsing`]. In this example, an order opens in the filtered list, where your team has the row's buttons:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/titles/orders.go#resources/global-search/5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Titles/OrderResource.php#resources/global-search/5]{meta='title="app/Admin/OrderResource.php"'}

If you return no link for a record, its result opens the record's own page. A record without a page is then left out.

A link must use `http`, `https`, `mailto` or `tel`, or be a path in your application. Any other kind could run code in the browser, so Halogen drops the result.

### Adding more links

You may offer other links beside a result using the :rust[`global_search_result_actions`]:go[`GlobalSearchResultActionsFunc`]:php[`actions`] method. This example writes to the customer, or opens their orders in another tab with the customer filter [from above](#searching-a-related-record):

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

By default, each resource shows up to ten results. You may change this using :rust[`global_search_results_limit`]:go[`GlobalSearchResultsLimit`]:php[`limit`], which takes at least one. To order the groups, use :rust[`global_search_sort`]:go[`GlobalSearchSort`]:php[`sort`]. Smaller numbers come first:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/limits/orders.go#resources/global-search/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Limits/OrderResource.php#resources/global-search/7]{meta='title="app/Admin/OrderResource.php"'}

### Finding the closest record first

By default, the records with the highest primary keys come first inside a group. :rust[In a [full-text search](../tables/searching.md), the best matches come before them.]:go[In a [full-text search](../tables/searching.md), the best matches come before them.] If your team types whole order numbers, put the closest records first using :rust[`rank_global_search_results`]:go[`RankGlobalSearchResults`]:php[`rankResults`]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/ranking]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/limits/orders.go#resources/global-search/ranking]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Ranking/OrderResource.php#resources/global-search/ranking]{meta='title="app/Admin/OrderResource.php"'}

For the search "INV-10", the group then has this order:

1. A record that has exactly "INV-10" in one of the searched columns.
2. A record with a searched column that starts with it, such as "INV-1042".
3. The other matches.

To find the closest records, the database compares every match of the search, so a common word takes longer in a large table.

If you sort the query yourself in :rust[`modify_global_search_query`]:go[`ModifyGlobalSearchQueryFunc`]:php[`queryUsing`], your order comes before the closest match.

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

## Including nested records [#include-nested-records]

Global search also finds the records of a [nested resource](nested-resources.md), so your team doesn't have to open the parent first. Name the parent in the details, since "Desk lamp" alone doesn't say which order it's in:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/12]{meta='title="src/admin/resources/order_items.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/nested/order_items.go#resources/global-search/12]{meta='title="admin/order_items.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/OrderItemResource.php#resources/global-search/12]{meta='title="app/Admin/OrderItemResource.php"'}

Users only find an item if they can reach its order. The link opens the item under that order.

## Searching your own sources

You may add results that don't come from a resource, such as the pages of your team's handbook. Write a `GlobalSearchProvider` that names the group and returns its results in order:

::include[../../rust/examples/shop/src/admin/search/handbook.rs#resources/global-search/9]{meta='title="src/admin/search/handbook.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/search/handbook.go#resources/global-search/9]{meta='title="admin/search/handbook.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Handbook.php#resources/global-search/9]{meta='title="app/Search/Handbook.php"'}

The :rust[`id`]:go[`ID`]:php[`id`] must be unique in the panel and written in kebab case. Add the provider to the panel using the :rust[`global_search_provider`]:go[`GlobalSearchProviders`]:php[`globalSearchProviders`] method:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/10]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/admin/panel.go#resources/global-search/10]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Snippets.php#resources/global-search/10]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::warning
Halogen can't check who may read a provider's results. If some are private, check the user before you return them.
:::

If a result or one of its links has an address that isn't allowed, Halogen drops the whole result and reports it.

These groups come after those of the resources. A search has two seconds in total. :rust[If a source takes longer, Halogen leaves out its group and writes a line to the log.]:go[If a source takes longer, Halogen leaves out its group and writes a line to the log.]:php[Halogen asks one source after another. Once the time is up, it leaves out those that it hasn't asked yet and writes a line to the log.]

## Configuring the palette's search

The palette waits half a second after the last key before it searches. You may change this using :rust[`global_search_debounce`]:go[`GlobalSearchDebounce`]:php[`globalSearchDebounce`, in milliseconds], up to five seconds. You may also choose the shortcuts that open the palette using :rust[`global_search_key_bindings`]:go[`GlobalSearchKeyBindings`]:php[`globalSearchKeyBindings`]:

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/11]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/palette/panel.go#resources/global-search/11]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/GlobalSearch/Snippets.php#resources/global-search/11]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[`primary` is `Cmd` on a Mac and `Ctrl` elsewhere.]:go[`mod` is `Cmd` on a Mac and `Ctrl` elsewhere.]:php[`primary` is `Cmd` on a Mac and `Ctrl` elsewhere.] Your list replaces the default shortcut and needs at least one entry.

Halogen searches for the first 1,000 characters. Each user may send 60 searches per minute.

### Turning search off

If the palette should only list pages and commands, turn off the search for records using the :rust[`without_global_search`]:go[`WithoutGlobalSearch`]:php[`withoutGlobalSearch`] method:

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
| Related columns | `(relationship, column)` | `&o.Customer.Name` | `$order->customer->name` | Search a column of a related record. |
| Words | `split_global_search_terms` | `SplitGlobalSearchTerms`, `WithoutSplitGlobalSearchTerms` | `splitTerms`, `withoutSplitTerms`, `withoutSplitGlobalSearchTerms` | Match each word or the whole phrase. |
| Query | `modify_global_search_query` | `ModifyGlobalSearchQueryFunc` | `queryUsing` | Load relationships or change the order. |
| Title | `global_search_result_title` | `GlobalSearchResultTitleFunc` | `titleUsing` | Build the title of a result. |
| Details | `global_search_result_details` | `GlobalSearchResultDetailsFunc` | `detailsUsing` | Show values below the title. |
| Link | `global_search_result_url` | `GlobalSearchResultURLFunc` | `urlUsing` | Open another page. |
| More links | `global_search_result_actions` | `GlobalSearchResultActionsFunc` | `actions` | Offer links beside the result. |
| One link | `UrlAction::new`, `url_with`, `open_url_in_new_tab` | `GlobalSearchAction` | `UrlAction::make`, `urlUsing`, `openUrlInNewTab` | Set a link's text, address and tab. |
| Hidden link | `visible_with`, `visible_for` | Leave it out of the slice | `visibleUsing`, `visibleFor` | Show a link for some records or users. |
| Limit | `global_search_results_limit` | `GlobalSearchResultsLimit` | `limit` | Change the number of results. |
| Closest first | `rank_global_search_results` | `RankGlobalSearchResults` | `rankResults` | Put exact matches first. |
| Order | `global_search_sort` | `GlobalSearchSort` | `sort` | Order the groups. |
| Own source | `global_search_provider` | `GlobalSearchProviders` | `globalSearchProviders` | Add results from outside the resources. |
| Delay | `global_search_debounce` | `GlobalSearchDebounce` | `globalSearchDebounce` | Change the wait after typing. |
| Shortcuts | `global_search_key_bindings` | `GlobalSearchKeyBindings` | `globalSearchKeyBindings` | Choose the keys that open the palette. |
| Off | `without_global_search` | `WithoutGlobalSearch` | `withoutGlobalSearch` | Stop the palette from searching records. |
