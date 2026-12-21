---
title: "Query strings and saved-view state"
description: Table query parameters, explicit clearing, nesting bounds, the list that a record page follows and the query and layout saved by a view.
type: reference
related:
  - shared/records
  - shared/pages
  - shared/routes
---

A table's URL carries its search, sort, filters, group, tab and pagination. The server accepts the operations declared by that table and returns the applied state as `query`.

## Query grammar

| Parameter | Example | Meaning |
|---|---|---|
| `search` | `search=headphones` | Search searchable columns |
| `search_columns[column]` | `search_columns[name]=wireless` | Search a column independently |
| `sort` | `sort=-placed_at,number` | Ordered sort levels, descending with `-` |
| `group` | `group=-status` | Group before sorting; `group=` clears the default |
| `tab` | `tab=pending` | Open list tab |
| `filter[name]` | `filter[status]=pending` | Scalar filter |
| `filter[name][]` | `filter[status][]=pending&filter[status][]=processing` | List filter |
| `filter[name][key]` | `filter[placed_at][from]=2026-11-01` | Filter form values |
| `page`, `per_page` | `page=2&per_page=25` | Numbered page and an allowed page size |
| `cursor` | `cursor=opaque-value` | Cursor page |
| `total` | `total=320` | Count retained when changing numbered pages |

Browsers percent-encode the brackets. A request can use their encoded spelling without changing their meaning.

Only `tab` opens a tab. Under `filter`, `tab` is a filter's name like any other, which a table without a filter of that name drops.

Sort reads at most five levels. Filters nest at most 16 levels and take at most 1000 values. A query builder accepts at most 100 rules and nesting five levels deep. These parser limits also apply to bracketed input; an arbitrary JSON object isn't a way around them.

## Clearing defaults

No filter parameter allows the table's default filters. `filter[]=` explicitly clears every filter. An empty group explicitly removes default grouping. Removing those clear markers can restore defaults on the next visit.

Tables embedded in a page namespace their state. An items relation manager uses `items[search]` and `items[filter][status]`; a schema page's table uses `table[...]`.

## Links to a list's records

A link from a list to a record's Edit or View page carries the list's query, and the page's previous and next records follow it.

| Parameter | Example | Meaning |
|---|---|---|
| `list` | `list=tab%3Dpending%26sort%3Dplaced_at` | The list's query string without its page, encoded as one value. It is empty for the list as it opens |
| `lens`, inside `list` | `list=lens%3Dlate-orders` | The lens whose list it is |

The server reads `list` as it reads the list's own URL, with the same limits and for the user of the request. It answers with the page's `recordNavigation`, which the page asks for after it shows:

```json
{ "previous": "10262", "next": "10264", "position": 2, "total": 40 }
```

`previous` and `next` are route keys, `null` at the list's ends. `position` is `null` for a record that the list doesn't match, and both counts are `null` past what the server counts. The prop itself is `null` for a list that the user can't open, and absent without `list`.

A save sends `list` with its own URL, so that its redirect back to the record keeps it.

## Links to actions

A page's URL can open the modal of an action that the page shows. The user confirms before anything runs, also where the action's own button asks nothing.

| Parameter | Example | Opens |
|---|---|---|
| `action`, `record` | `action=mark-as-shipped&record=42` | The action of a row or of the record page's header, on that record |
| `action`, `records[]` | `action=mark-selected-as-shipped&records[]=42&records[]=43` | The toolbar's bulk action, on those records, which the list selects |
| `action` | `action=sync-prices` | The action of the page's header or of the toolbar that runs on no record |
| `version`, `versions[key]` | `version=7`, `versions[42]=7` | Beside a record, the version that the run sends for an action that requires one |

The server checks the action when the modal opens on a record, and again when it runs.

## Returned state

Every `TableQuery` contains `search`, `searchColumns`, `sort`, `group`, `page`, `cursor`, `perPage`, `filters` and `tab`. Nullable scalar props stay present even when unused. `filters` holds the filters' values alone, by filter name. `tab` names the open tab: the one the URL asks for, or else the table's default tab or its first, and `null` for a table without tabs.

```json
{
  "search": null,
  "searchColumns": {},
  "sort": [{ "name": "placed_at", "descending": true }],
  "group": null,
  "page": 1,
  "cursor": null,
  "perPage": 25,
  "filters": { "status": ["pending", "processing"] },
  "tab": "pending"
}
```

Use the returned query to display the applied controls. Unsupported sort columns and filter names don't expand the resource's query capabilities. Page and size values in the wire are nullable nonnegative safe integers; the table's permitted sizes further constrain requests.

## Query builder rules

A rule contains `constraint`, `operator` and an optional `value`. An inverse operator ends in `.inverse`. An OR block contains an `or` array of groups; each group joins its rules with AND.

```json
{
  "or": [
    [{ "constraint": "name", "operator": "contains", "value": "wireless" }],
    [{ "constraint": "stock", "operator": "equals", "value": "0" }]
  ]
}
```

This illustrates the rule envelope. The table's declared constraints determine which operator names and value forms it accepts. A rule value can be a string, a list of strings or named string fields.

## Saved views

A `SavedView` contains `id`, `name`, `state`, `shared`, `isDefault` and `isOwn`. Its `state` has required `query` and nullable `layout`. The query is the URL query without `?` and without its page. A null layout leaves the viewer's layout unchanged.

```json
{
  "query": "filter%5Bstatus%5D=pending&sort=placed_at&per_page=25",
  "layout": null
}
```

A non-null layout contains `columnVisibility`, `columnOrder`, `pinned`, `columnSizing` and `density`. Sizing values are nonnegative integer pixels; density is `compact` or `comfortable`. Only the table's columns survive application of a saved layout.

The `SavedViews` wrapper contains `views` and `canShare`. It lists the user's own views before shared views, in name order within each set. Ownership controls changes; sharing gives another user access to apply or copy a view. The server reapplies the table's whitelist when loading saved state.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
