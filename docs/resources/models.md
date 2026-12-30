---
title: Model Keys and Connections
description: Use a UUID, a ULID or text as a primary key, list a database view, read a second database, and see what a composite primary key needs.
---

## Introduction

A resource reads its records through your model, so it follows what the model says about its key and its table. You don't repeat any of this in the resource.

Most models have a number as their key and a table in the default database. This page is about the others.

## Choosing a key

The panel finds each record by the key of its model. All of these work:

:::rust
| Key | How the model declares it | Who fills it in |
|---|---|---|
| A number | `pub id: i64` | The database |
| A UUID | `pub id: Uuid` | Laravel |
| A ULID | `pub id: Ulid` | Laravel |
| Text, such as a country code | `pub code: String` with `#[key]` above it | You |
:::

:::go
| Key | How the model declares it | Who fills it in |
|---|---|---|
| A number | `ID int64` | The database |
| A UUID | `ID uuid.UUID` | Laravel |
| A ULID | `ID string` with the tag `db:",ulid"` | Laravel |
| Text, such as a country code | `ID string` with the tag `db:"code"` | You |
:::

:::php
| Key | How the model declares it | Who fills it in |
|---|---|---|
| A number | Nothing, or the name of the column in `$primaryKey` | The database |
| A UUID | `use HasUuids` | Laravel |
| A ULID | `use HasUlids` | Laravel |
| Text, such as a country code | `$primaryKey = 'code'`, `$keyType = 'string'` and `$incrementing = false` | You |
:::

If your team types the key, add a field for it to the form, and make it [unique](../forms/validation.md#keep-a-value-unique). A save that changes the key moves the record to another address. The related records keep the old key, unless a foreign key in your database [updates them](https://www.postgresql.org/docs/current/ddl-constraints.html#DDL-CONSTRAINTS-FK).

### Keys that no address can hold

The key is a part of the address of its record, such as `/admin/countries/VN`. Spaces, accents and characters such as `?` and `%` are fine, because Halogen encodes them. A few keys can't be part of an address:

:::rust
- `.` and `..`, which a browser removes
- `create`, which opens the Create page
:::

:::go
- `.` and `..`, which a browser removes
- `create`, which opens the Create page
:::

:::php
- `.` and `..`, which a browser removes
- `create`, which opens the Create page
- a key with a `/`, which Laravel reads as two parts of an address
:::

If your records may have such a key, use another unique column in the address. See [linking to a resource](labels-and-urls.md#linking).

## Composite keys

The panel needs a key of one column. :rust[A model with two `#[key]` fields doesn't compile.]:go[In Laravel Go, that is the `ID` field of the model.]:php[If a model's `$primaryKey` is `null` or a list of columns, the panel's test fails and names the model.]

If the primary key of your table has several columns, add a column with an ID of its own. Keep the old columns unique with an index.

You don't need this for a table that only joins two models, such as products and tags. It needs no model, and your team edits it from either side. See [managing relationships](managing-relationships.md).

## Listing a database view

A resource can list a view as it lists a table. The view needs a column whose value is different in every row, which is the key. This one counts the customers of each country:

```sql
CREATE VIEW country_totals AS
SELECT country, COUNT(*) AS customers
FROM customers
WHERE country IS NOT NULL
GROUP BY country
```

The model names that column as its key:

::include[../../rust/examples/shop/docs/resources/src/model_keys.rs#resources/models/view]{meta='title="src/models/country_total.rs"'}

::include[../../go/examples/shop/docs/resources/models/country_total.go#resources/models/view]{meta='title="models/country_total.go"'}

::include[../../php/examples/shop/docs/models/CountryTotal.php#resources/models/view]{meta='title="app/Models/CountryTotal.php"'}

Your team can search, sort and filter the list, and export it. Nobody can save a record to such a view, so refuse :rust[`create`, `update` and `delete`]:go[`Create`, `Update` and `Delete`]:php[`create`, `update` and `delete`] in its [policy](../users/policies.md). The panel then hides their buttons and closes their pages. If your team should open a row, allow :rust[`view`]:go[`View`]:php[`view`].

The database counts again each time the list loads. If that is slow, use a table that a scheduled job fills.

## Reading a second database

:::rust
Add the connection to `src/config/database.rs`, as [Laravel's docs](https://laravel.com/rust/docs/0.x/database#defining-more-connections) show. Then name it in the model, as in `#[model(connection = "stock")]`. The list, the forms, the actions, the imports and the exports of its resource all use that database.
:::

:::go
In Laravel Go, a model doesn't name its database. A resource reads the default one. To list records from another, write a [record store](custom-data-sources.md) that gives `db.Connection(ctx, "stock")` to its queries. [Laravel's docs](https://laravel.com/go/docs/0.x/database#defining-more-connections) show how to add the connection.
:::

:::php
Add the connection to `config/database.php`, as [Laravel's docs](https://laravel.com/docs/13.x/database#configuration) show. Then name it in the model, as in `protected $connection = 'stock';`. The list, the forms, the actions, the imports and the exports of its resource all use that database.
:::

The panel's own tables, such as the [history](activity-log.md) and the [notifications](../panels/notifications.md), stay in the default database.

:::rust
Your team can choose a record of another database in a select, and see it in the list. Name the connection in both models, because a relationship to a model without one uses the connection of the record.

A database can't join a table of another one, so the panel doesn't start if the list sorts, groups or filters by the related model. Its message names the column. A search works through a relationship to one record, as long as a word finds 1,000 related records at most. Through a relationship to several, the panel refuses it too. [Global search](global-search.md) can't look in the related model through either, so the panel refuses that as well.
:::

:::php
Your team can choose a record of another database in a select, and see it in the list. Name the connection in both models, because a relationship to a model without one uses the connection of the record.

A database can't join a table of another one. If the list sorts, groups or searches by a column of the related model, or the [global search](global-search.md) looks in one, the panel's test fails and names the column. A `SelectFilter::relationship` works, because the record holds the key that it compares.
:::
