---
title: Records and queries
description: Keep route keys intact, read permissions and pagination, and encode list controls, record navigation and saved views.
type: reference
related:
  - shared/pages
  - shared/routes
  - shared/broadcasts
---

A [record](https://github.com/halogenhq/halogen/blob/main/contract/v1/records.schema.json) contains the attributes this user can read in this projection. Preserve column spelling. An absent attribute may appear on Edit. An explicit `null` clears its value.

## Record values and keys

Keep route keys separate from primary keys. `RecordKey` accepts strings and integers within ±9007199254740991. Preserve UUIDs, ULIDs and larger integers as strings.

| Map by route key | Use |
|---|---|
| `can` | Offer `view`, `update` and `delete` as listed. `canCreate` applies to the page. |
| `bulkActions` | Allow selection for the listed action IDs. |
| `recordVersions` | Return the opaque integer or string for versioned writes. |
| `recordUrls` | Follow the custom link, leave a null row unlinked or use the record page without an override. |

`fileUrls` and `downloadUrls` group preview and attachment URLs by field, then by stored path. Submit the stored path. Signed URLs expire. A downloadable field can preserve the original filename.

## Paginators

Every [paginator](https://github.com/halogenhq/halogen/blob/main/contract/v1/paginator.schema.json) carries `data`, `per_page`, `next_page_url` and `prev_page_url`. Missing destinations have value `null`.

| Shape | Other metadata |
|---|---|
| Simple | `current_page` from 1, nullable `from` and `to`. `path`, `first_page_url` and `current_page_url` can be absent. |
| Length-aware | Numbered positions plus `path`, `total`, `last_page`, `first_page_url`, `last_page_url` and `links`. Each link has `url`, `label`, `active` and optional nullable `page`. |
| Cursor | `path`, nullable `next_cursor` and `prev_cursor` |

A gap in `links` omits `page`. An unavailable direction sets it to `null`.

Group `start` and `count` refer to this page. A group can continue across pages. Read nullable `key` and `title` and optional `summaries`.

## Query strings [#query]

### Query grammar

```text
/admin/orders?tab=pending&sort=-placed_at,number&filter[status][]=pending&per_page=25
```

| Parameter | Meaning |
|---|---|
| `search`, `search_columns[email]` | Search globally or by column. |
| `group`, `sort` | Group first. Sort by up to five comma-separated names. Prefix either with `-` to reverse. Empty `group` clears grouping. |
| `page`, `cursor`, `per_page`, `total` | Position, size and reusable count. |
| `tab`, `locale` | List tab and page-wide content locale. |
| `filter[name]` | Scalar, `[]` list or `[key]` fields. Limit each to 1,000 values and 16 levels. `filter[]=` clears defaults. |

Prefix embedded queries as `items[search]` or `table[search]`. Keep `locale` outside. Builder rules use `filter[builder][i][constraint]`, `operator` and optional `value`. Append `.inverse` to negate. `[or][g][i]` groups alternatives of AND rules. Limit builders to 100 rules and five levels.

### Links to actions

Open the modal named by `action`. Ask for confirmation even when the trigger normally runs immediately. Add `record` and optional `version`, or `records[]` and `versions[key]` for bulk selection. Remove these parameters when opening. Never execute on navigation.

### Links to a list's records

A link from a list to a record's page carries the list's query in `list`, such as `list=tab%3Dpending%26sort%3Dplaced_at`: the query without its page, as one value, empty for the list as it opens. A lens's list holds `lens`. The server reads it as the list's own URL, for the request's user, and a save sends it on so that its redirect keeps it.

The page asks for `recordNavigation` after it shows:

```json
{ "previous": "10262", "next": "10264", "position": 2, "total": 40 }
```

`previous` and `next` are route keys, `null` at the ends. `position` is `null` when the list doesn't match the record, and both counts are `null` past what the server counts. The prop is `null` for a list the user can't open and absent without `list`.

### Returned state

Display the applied [TableQuery](https://github.com/halogenhq/halogen/blob/main/contract/v1/query.schema.json). Keep nullable keys present. Only `locale` is optional.

```json
{
  "search": null, "searchColumns": {}, "group": null,
  "sort": [{"name":"placed_at","descending":true}],
  "page": 1, "cursor": null, "perPage": 25,
  "filters": {"status":["pending"]}, "tab": "pending"
}
```

`tab` falls back to the default or first tab and stays null without tabs. `filter[tab]` names an independent filter.

### Saved views

`SavedViews` returns `canShare` and `views`, owned first. Each has `id`, `name`, `shared`, `isOwn`, `isDefault` and `state`. Owners can edit. Other users can apply or copy shared views.

Store `state.query` without `?` or page. A null `layout` preserves current settings. Otherwise apply `columnVisibility`, `columnOrder`, `pinned`, pixel `columnSizing` and `compact` or `comfortable` density to known columns.
