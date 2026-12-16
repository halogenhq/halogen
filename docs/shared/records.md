---
title: "Records, permissions and paginators"
description: Record projections, exact keys, per-record permissions, version tokens and the three paginator representations.
type: reference
related:
  - shared/pages
  - shared/query
  - shared/flash-and-errors
---

Records carry the attributes that a page needs and the current user may see. The attribute object is an extension point; permission maps, URL maps and paginator metadata have defined shapes.

## Record values and keys

`ResourceRecord` is an open object. Column names retain their stored spelling, including snake_case. A table projection and an edit or View projection can differ. Don't assume a list row contains hidden form fields.

```json
{
  "id": "9007199254740992",
  "number": "10263",
  "shipping_country": "US",
  "notes": null
}
```

A `RecordKey` is a string or an integer within ±9007199254740991. UUIDs, ULIDs and integers beyond that range are strings. Route keys identify records in URLs; they needn't be the numeric primary key. Keep string keys as strings in selections, maps and requests.

An omitted attribute wasn't supplied by that projection. `null` is an explicit value. Treating both as an empty string loses information when merging a save.

## Permissions

`can` maps route keys to arrays of `view`, `update` and `delete`. `canCreate` is a separate page flag. `bulkActions` maps route keys to allowed bulk-action IDs. A row with no allowed bulk action cannot be selected.

```json
{
  "can": { "10263": ["view", "update"], "10264": ["view"] },
  "bulkActions": { "10263": ["mark-selected-as-shipped"], "10264": [] },
  "recordVersions": { "10263": 3 }
}
```

These maps describe controls the renderer may show. Every endpoint repeats authorization. Cached UI permissions can't authorize a write.

`recordVersions` maps keys to integer or string version tokens. A versioned bulk action sends the tokens back for selected records. Keep tokens opaque instead of incrementing them in the browser.

## Record links and files

`recordUrls` maps route keys to a URL or `null`. An explicit `null` makes that row unlinked. Where the table supplies no custom URL, the renderer uses the record page.

`fileUrls` maps a field name to a map of stored paths and preview URLs. The stored path remains the field value. A private file's preview URL is signed and expires; don't persist that URL as the path.

`downloadUrls` has the same shape, for the files of a `downloadable` field. Each URL is signed and expires, and it answers the file as an attachment under the name it had on the user's computer, where the field keeps that name, or else under its stored name. The server signs the name with the path, so a link can't be edited to download a file under another name.

## Paginators

The `Records` union contains three objects. All have `data` and `per_page`. Pagination retains snake_case keys.

| Shape | Required metadata beside data and size |
|---|---|
| Numbered with total | `current_page`, `first_page_url`, `from`, `last_page`, `last_page_url`, `links`, `next_page_url`, `path`, `prev_page_url`, `to`, `total` |
| Numbered without total | `current_page`, `from`, `next_page_url`, `prev_page_url`, `to` |
| Cursor | `path`, `next_cursor`, `next_page_url`, `prev_cursor`, `prev_page_url` |

A simple paginator can also contain `path`, `first_page_url` and `current_page_url`. Halogen-built simple pages omit those URLs. Don't require them to identify a simple page.

```json
{
  "current_page": 1,
  "data": [],
  "from": null,
  "next_page_url": null,
  "per_page": 10,
  "prev_page_url": null,
  "to": null
}
```

Numbered pages start at 1. Positions, counts and page sizes are nonnegative safe integers. `from` and `to` are nullable on empty pages. Next and previous URLs, and cursor values, use explicit `null` when unavailable.

Each numbered paginator link has required `url`, `label` and `active`, and optional nullable `page`. A gap labelled `...` omits `page`; an unavailable previous or next link has `page: null`. Preserve that distinction.

## Group boundaries

A grouped page sends ordered `RecordGroup` values with required nullable `key` and `title`, and nonnegative `start` and `count`. Those offsets describe contiguous records on this page. A group can continue onto another page. Optional `summaries` contains values keyed by column name; it doesn't imply that the page includes every record in the group.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
