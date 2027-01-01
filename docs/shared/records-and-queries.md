---
title: Records & Queries
description: Read the rows of a list, turn its pages, and read or write the search, filters and order in its URL.
---

## Introduction

A list has two halves. `records` holds the rows of the page, and `query` says how they were found. Both come together, and so does `can`, which says what the user may do with each row.

The search, the filters, the order and the page are all in the URL. A user may therefore bookmark a list or send it to a colleague, and you may link to one from anywhere.

## Reading a record

A record is an object with the columns of the model, spelled as they are in the database:

```json
{ "id": 42, "number": "10320", "status": "pending", "notes": null }
```

The server only sends what this page shows and what this user may see. If an attribute is missing, it may still appear on the Edit page. If it is `null`, it is empty.

A record may also have a few keys that start with a dollar sign. The server worked out their values for this record:

| Key | Holds |
|---|---|
| `$title` | The title of the record, if the resource sets one. |
| `$cells` | What a function gave a cell, such as its tooltip or its color, by column. |
| `$locales` | The language that a translated text came from, when the one shown had none. |
| `$html` | The formatted text that an entry of a form shows beside the field that edits it, by entry. |
| `$maxValues` | The number that fills a progress bar, if it differs for each record. |
| `$color` | The color that tints the record's row or card. |
| `$layoutColor` | The color that the calendar or the planner draws the record in, in place of its own `color`. |

### Keys

Each record has a route key, which is the one in its URL. It may differ from the primary key: the order with the ID 42 may live at `/admin/orders/10320`.

A key is text or a whole number. JavaScript can't hold every large number exactly, so a number is never above 9007199254740991 or below -9007199254740991. Larger keys arrive as text, and so do UUIDs and ULIDs.

A list of keys that you send is always text. For a [bulk action](routes.md#actions), turn a number into text first, in `keys` and in `except`. `recordKey(resource, record)` in core returns the key of a record as text.

### What the user may do

These props have one entry for each row, by its route key:

| Prop | Holds |
|---|---|
| `can` | Any of `view`, `update` and `delete`. Offer only what is listed. |
| `recordActions` | The state of each action on the row. |
| `bulkActions` | The bulk actions that accept the row. |
| `recordVersions` | The [version](routes.md#versions) of the row. Send it back when you write a cell, move the row or run a bulk action, so that nobody overwrites a change they haven't seen. |
| `recordUrls` | Where the row leads, if the table sets its own links. |

If `recordUrls` has a value for the row, use it. If the value is `null`, the row isn't a link. If the row isn't there, lead to its Edit page when `can` has `update`, or else to its View page when `can` has `view`. Otherwise the row leads nowhere. `rowTarget` from `@halogenhq/core/table` follows these rules.

`canCreate` is a single value, because it belongs to the list.

### Files

A file field holds the path of a stored file. The links are in separate props, grouped by the field and then by the path: `fileUrls` to show a file, and `downloadUrls` to download it. A download may have the name that the user gave the file.

A field, an entry or a column that opens its files also has their details. A field has them in `fileDetails`, grouped like the links. An entry or a column has a list of them, or a single one, as its value in the record.

| Key | What it holds |
|---|---|
| `name` | The name to show. |
| `size` | The size in bytes. |
| `type` | The type that the server read from the file's first bytes. |
| `viewer` | What shows the file: `image`, `pdf`, `audio` or `video`. |
| `url` | The address that the viewer loads. |
| `downloadUrl` | The address that downloads the file. |
| `expiresAt` | When the two addresses stop working, in Unix seconds. |

Open a file only if it has a `viewer`, and never choose one from its name. If there is no `viewer`, offer the download. If there is no `downloadUrl` either, the file is missing from its disk. An image column or entry may also hold a plain URL, which shows without opening.

The links stop working after a while. If a file's `expiresAt` is near, reload the prop that it came from before you open it. Use the links for display only, and send the path when you save.

## Turning pages

`records` is a page of rows in Laravel's format. Every kind has `data`, `per_page`, `next_page_url` and `prev_page_url`. The two links are `null` when there is no such page.

There are three kinds, and the table decides which one you receive:

| Kind | Also has |
|---|---|
| With a total | `current_page`, `last_page`, `total`, `from`, `to`, `path`, `first_page_url`, `last_page_url` and `links` |
| Simple | `current_page`, `from` and `to`. It may have `path`, `first_page_url` and `current_page_url`. |
| Cursor | `path`, `next_cursor` and `prev_cursor` |

Pages start at 1. `from` and `to` are the positions of the first and the last row, or `null` on an empty page.

Each of the `links` has a `url`, a `label`, a `page` and `active`. If `page` is missing, the link stands for a gap, which you show as three dots. If it is `null`, the link leads to a previous or next page that doesn't exist.

### Groups of rows

When the user groups a list, `groups` says where each group begins on this page and how many of its rows are here. A group may go on to the next page. Its `key` and `title` may be `null`, for rows without a value. It may have `summaries` as well.

## Reading and writing the URL [#query]

This URL shows the pending orders, with the latest first:

```text
/admin/orders?tab=pending&sort=-placed_at,number&filter[status][]=pending&per_page=25
```

These are the parameters:

| Parameter | Meaning |
|---|---|
| `search` | The text in the search field. |
| `search_columns[email]` | The text in the search field of one column. |
| `sort` | Up to five columns, separated by commas. A minus reverses the order. |
| `group` | The column to group by, which may have a minus too. The groups come first, and `sort` orders the rows inside them. An empty value removes the group. |
| `tab` | The tab of the list. |
| `filter[status]` | The value of a filter. |
| `page`, `cursor`, `per_page` | The page and its size. |
| `total` | The total that you already know, so the server doesn't count again. |
| `locale` | The language of the content, in a list with translations. |

If a page has more than one table, each has a prefix. The table of a relation manager may use `items[search]`, and the table of a custom page `table[search]`. `locale` never has a prefix, because it belongs to the page.

### Filters

A filter with one value is `filter[status]=pending`. A list uses `filter[status][]`, and a filter with several fields names each one, as in `filter[total][min]`. To remove the filters that a table starts with, send an empty `filter[]=`.

A filter accepts up to 1,000 values, 16 levels deep.

### The query builder

The query builder lets a user combine rules. Each rule has a number, a `constraint`, an `operator` and in most cases a `value`:

```text
filter[builder][0][constraint]=total&filter[builder][0][operator]=is_min&filter[builder][0][value]=100
```

To turn a rule around, add `.inverse` to its operator. The inverse of `contains`, `starts_with`, `ends_with`, `equals` and `is` also keeps the records without a value, and the others leave them out. All rules must match. For alternatives, use an `or` rule, as in `filter[builder][0][or][1][0][constraint]`. The first number is the rule, the second the alternative, and the third a rule inside it.

A builder accepts up to 100 rules, five levels deep.

### What the server read

`query` is what the server understood from the URL. Show this and not the URL, because the server leaves out what it doesn't know and fills in the defaults:

```json
{
  "search": null,
  "searchColumns": {},
  "group": null,
  "sort": [
    { "name": "placed_at", "descending": true },
    { "name": "number", "descending": false }
  ],
  "page": 2,
  "cursor": null,
  "perPage": null,
  "filters": { "status": ["pending"] },
  "tab": "pending"
}
```

Every key is there, except for `locale`, which only appears in a list with translations. `page` and `perPage` are `null` when the URL doesn't ask for them. Read the page on screen and its size from the paginator instead. If the URL names no tab, `tab` is the default one, or the first. It is `null` in a list without tabs. A filter may also be called `tab`, and it has nothing to do with the tabs.

Every value in `filters` is text, as in the URL. If a filter has a form, fill the form from the prop `filterForms`. For each filter it holds the values with the types of their fields:

```json
{
  "orders_of": {
    "values": { "customer_id": 42, "min_total": "100" },
    "optionLabels": { "customer_id": "Ethan Carter" }
  }
}
```

`optionLabels` holds the labels of the chosen records. A filter that isn't set, or whose value the server refused, isn't there. A table without a filter that has a form doesn't send the prop.

## Links to actions

A link may open the page with the modal of an action. Name the action in `action`, and the record in `record`:

```text
/admin/orders?action=mark-as-shipped&record=10320
```

For a bulk action, name the rows in `records[]`. You may add their [versions](routes.md#versions), as `version` for one record or `versions[10320]` for several. Send them when the user runs the action.

Never run the action when the page opens. Always ask first, even if its button would run it at once. Otherwise a link in an email could change data. Remove the parameters from the URL when the modal opens, so a reload doesn't open it again.

## Links to a list's records [#links-to-a-lists-records]

A user who works through a list wants to go from one record to the next. For this, the link of each row carries the query of the list, in `list`:

```text
/admin/orders/10320/edit?list=tab%3Dpending%26sort%3Dplaced_at
```

The value is the query as one text, without `page` and `per_page`. It is empty for a list as it opens. In a [lens](../resources/lenses.md), it also names the `lens`. Keep `list` when you save, so that the page keeps it as well. In core, `carriedList` writes the value.

Leave a link as it is when it already has a query or a `#`, such as a signed link. If the resource has `withoutRecordNavigation`, don't add `list` at all.

Once the page shows, ask for `recordNavigation`:

```json
{ "previous": "10319", "next": "10321", "position": 2, "total": 40 }
```

- `previous` and `next` are route keys. They are `null` at the ends of the list.
- `position` is `null` when the record has left the list, for example because it was shipped. It is also `null` when the record is further down than the server counts.
- `total` is `null` when the list has more rows than the server counts. `position` may still be there, for a record near the start.

The prop itself is `null` if the user can't open that list. It is missing if the URL has no `list`, or if the resource has `withoutRecordNavigation`.

## Saved views

A user may save the state of a list and give it a name. `savedViews` holds the views that they may use, with their own first. `canShare` says whether they may share one with others.

Each view has an `id`, a `name`, `isOwn`, `isDefault`, `shared` and a `state`. Only the owner may change a view. Others may use a shared one, or save a copy.

The `state` has two parts:

| Part | Holds |
|---|---|
| `query` | The query of the list, without the question mark and the page. |
| `layout` | How the table looks, or `null` to keep what the user has. |

A layout holds `columnVisibility`, `columnOrder`, `pinned`, `columnSizing` in pixels and `density`. A column may be gone since the view was saved, so ignore names that the table doesn't have.
