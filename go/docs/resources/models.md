# Model Keys and Connections

Use a UUID, a ULID or text as a primary key, list a database view, read a second database, and see what a composite primary key needs.

## Introduction

A resource reads its records through your model, so it follows what the model says about its key and its table. You don't repeat any of this in the resource.

Most models have a number as their key and a table in the default database. This page is about the others.

## Choosing a key

The panel finds each record by the key of its model. All of these work:

| Key | How the model declares it | Who fills it in |
|---|---|---|
| A number | `ID int64` | The database |
| A UUID | `ID uuid.UUID` | Laravel |
| A ULID | `ID string` with the tag `db:",ulid"` | Laravel |
| Text, such as a country code | `ID string` with the tag `db:"code"` | You |

If your team types the key, add a field for it to the form, and make it [unique](../forms/validation.md#keep-a-value-unique). A save that changes the key moves the record to another address. The related records keep the old key, unless a foreign key in your database [updates them](https://www.postgresql.org/docs/current/ddl-constraints.html#DDL-CONSTRAINTS-FK).

### Keys that no address can hold

The key is a part of the address of its record, such as `/admin/countries/VN`. Spaces, accents and characters such as `?` and `%` are fine, because Halogen encodes them. A few keys can't be part of an address:

- `.` and `..`, which a browser removes
- `create`, which opens the Create page

If your records may have such a key, use another unique column in the address. See [linking to a resource](labels-and-urls.md#linking).

## Composite keys

The panel needs a key of one column. In Laravel Go, that is the `ID` field of the model.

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

```go title="models/country_total.go"
import "go.laravel.com/model"

type CountryTotal struct {
	model.Model

	ID        string `json:"country" db:"country"`
	Customers int64  `json:"customers"`
}

```

Your team can search, sort and filter the list, and export it. Nobody can save a record to such a view, so refuse `Create`, `Update` and `Delete` in its [policy](../users/policies.md). The panel then hides their buttons and closes their pages. If your team should open a row, allow `View`.

The database counts again each time the list loads. If that is slow, use a table that a scheduled job fills.

## Reading a second database

In Laravel Go, a model doesn't name its database. A resource reads the default one. To list records from another, write a [record store](custom-data-sources.md) that gives `db.Connection(ctx, "stock")` to its queries. [Laravel's docs](https://laravel.com/go/docs/0.x/database#defining-more-connections) show how to add the connection.

The panel's own tables, such as the [history](activity-log.md) and the [notifications](../panels/notifications.md), stay in the default database.
