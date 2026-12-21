---
title: Global search
description: Search several resources from the command palette and control which matches, links and additional sources each user sees.
type: how-to
related:
  - resources/pages
  - resources/labels-and-urls
  - resources/relation-managers
  - panels/command-palette
---

Global search finds records across resources from the [command palette](../rust/panels/command-palette.md).

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/admin/customers.go#resources/global-search/1]{meta='title="admin/customers.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Columns | `globally_searchable_attributes` | `GloballySearchableAttributes` | Opt in with the columns to match. |
| Terms | `split_global_search_terms` | `SplitGlobalSearchTerms`, `WithoutSplitGlobalSearchTerms` | Match separate terms or keep the phrase together. |
| Query | `modify_global_search_query` | `ModifyGlobalSearchQueryFunc` | Load relations or order matching records. |
| Title | `global_search_result_title` | `GlobalSearchResultTitleFunc` | Replace the record title. |
| Details | `global_search_result_details` | `GlobalSearchResultDetailsFunc` | Add labelled values to distinguish matches. |
| Destination | `global_search_result_url` | `GlobalSearchResultURLFunc` | Replace the default record link. |
| Actions | `global_search_result_actions` | `GlobalSearchResultActionsFunc` | Add links beside the result. |
| Limit | `global_search_results_limit` | `GlobalSearchResultsLimit` | Return up to ten records per resource by default. Set a positive limit. |
| Order | `global_search_sort` | `GlobalSearchSort` | Put groups with smaller numbers first. |
| Sources | `global_search_provider` | `GlobalSearchProviders` | Register additional result groups on the panel. |
| Delay | `global_search_debounce` | `GlobalSearchDebounce` | Wait 500 ms after typing by default, up to five seconds. |
| Shortcuts | `global_search_key_bindings` | `GlobalSearchKeyBindings` | Choose at least one key combination. |
| Disable | `without_global_search` | `WithoutGlobalSearch` | Turn off global search for the panel. |

## Match related values

Match an order by its number or the customer's name. Use :rust[the belongs-to relation paired with its column]:go[`GlobalSearchRelationship`].

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/admin/orders.go#resources/global-search/2]{meta='title="admin/orders.go"'}

Search follows the [table search settings](../rust/tables/search.md). It skips columns the table withholds from the user. :rust[Use `split_global_search_terms = false` to match a whole phrase.]:go[Use `WithoutSplitGlobalSearchTerms` on the panel to match whole phrases by default.]

Load the customer in the search query to show the name alongside the match.

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/4]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/details/orders.go#resources/global-search/4]{meta='title="admin/orders.go"'}

## Change titles and destinations

The user must be able to list the resource and view or update the matched record. A custom destination keeps those checks. Return only details the user may read.

Result actions are links. Use :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`] for a separate tab. Halogen drops a result if its destination or an action uses a scheme outside `http`, `https`, `mailto` and `tel`.

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/titles/orders.go#resources/global-search/5]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/6]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/links/customers.go#resources/global-search/6]{meta='title="admin/customers.go"'}

## Limit and order the results

Full-text relevance comes before custom ordering. Higher primary keys break ties. The resource's sort setting orders whole groups.

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/limits/orders.go#resources/global-search/7]{meta='title="admin/orders.go"'}

## Search your own sources

A `GlobalSearchProvider` supplies an :rust[`id`]:go[`ID`], a :rust[`label`]:go[`Label`] and ordered :rust[`results`]:go[`Results`]. Check the user inside the provider before returning private links.

::include[../../rust/examples/shop/src/admin/search/handbook.rs#resources/global-search/9]{meta='title="src/admin/search/handbook.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/search/handbook.go#resources/global-search/9]{meta='title="admin/search/handbook.go"'}

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/10]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/admin/panel.go#resources/global-search/10]{meta='title="admin/panel.go"'}

## Configure request behaviour

Search takes at most 1,000 characters and skips blank searches. The route limits requests to 60 per minute. Open the palette with `Cmd+K` or `Ctrl+K`.

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/11]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/palette/panel.go#resources/global-search/11]{meta='title="admin/panel.go"'}

## Include nested records

A match must belong to a parent the user can reach. The link includes both route keys.

::include[../../rust/examples/shop/docs/resources-data/src/global_search.rs#resources/global-search/12]{meta='title="src/admin/resources/order_items.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/nested/order_items.go#resources/global-search/12]{meta='title="admin/order_items.go"'}

## Check the results

Compare a permitted match and its URL with a record the same user must never find.

::include[../../rust/examples/shop/docs/resources-data/tests/samples/global_search.rs#resources/global-search/13]{meta='title="tests/global_search.rs"'}

::include[../../go/examples/shop/docs/resources/global-search/tests/search_test.go#resources/global-search/13]{meta='title="tests/search_test.go"'}
