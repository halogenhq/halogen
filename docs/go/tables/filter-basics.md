---
title: Filter basics
description: Configure shared filter labels, URL names, visibility in the filter form and default values.
type: reference
related:
  - tables
  - tables/filter-layout
  - tables/select-filter
  - testing/tables
prerequisites:
  - tables
filament: BaseFilter
---

Shared filter options identify a query restriction and control how its input appears.

## Usage

Declare a persistent status filter and a separate shipment filter on the orders table. Each filter's constructor takes a pointer to a field of the probe that the resource's table function receives, and `Table.Filters` lists the filters above the records:

::include[../../../go/examples/shop/docs/tables/filter-basics/admin/orders.go#tables/filter-basics/1]{meta='title="admin/orders.go"'}

**Binds to:** the table's model, through the filter's field, its relationship or its query function.

**Checked at boot:** each filter's field, which must be a column of the table's model, and each filter's name, which must be unique within the table. [Filter declarations](#tablefilters) shows the error.

### Filter declarations [#tablefilters]

`Table.Filters` takes any mix of filters, in the order the filter form shows them, and a second call adds to the first. The panel refuses at boot a filter over a field outside the table function's probe, and two filters of one name, whose error names the filter and asks you to keep one. `laravel.New` returns, for Shop's orders table with a ternary filter over a customer's phone:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: a field of type *string isn't a column of Order: pass a pointer to one of its columns' fields, such as &p.Name
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#label) | `Label` | a `string` or an `i18n.Label` | The filter's label. |
| [Query name](#name) | `Name` | `string` | The key the filter reads from the URL. |
| [Persistent control](#always_visible) | `AlwaysVisible` | — | Keeps the filter on screen whatever the user does. |
| [Default value](#default) | `Default` | the filter's value | Filters the list while the URL sets no filter. |

The filters of package `table` share these setters, apart from the exceptions their sections name.

## Every filter's options

### Label

`Label` takes words, or a catalog's label that reads in the request's locale. Without one, the column's name becomes the label in sentence case, `placed_at` as **Placed at**, and a relationship's filter takes the relationship's name, **Category** for `category`. Give a filter its own label where the column's name doesn't read as the panel user's word.

[`SelectFilter.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Label)

### Query name [#name]

`Name` sets the key inside `filter[name]`, in place of the default, as the orders' `shipped` filter of `shipped_at` does. The default is the column's name, or the relationship's for a relationship's filter. `table.NewQueryFilter`, `table.NewFormQueryFilter`, `table.NewQueryTernaryFilter` and `table.NewCustomFilter` take their name as their first argument. The open tab has a key of its own, `?tab=`, so any name is a filter's to take.

[`TernaryFilter.Name` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#TernaryFilter.Name)

### Persistent control [#always_visible]

Call `AlwaysVisible()` on a filter that users need in view. Once one filter of a table declares it, each of the others shows only while it filters the list, or after the user adds it from **Add filter**.

[`SelectFilter.AlwaysVisible` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.AlwaysVisible)

### Default value [#default]

Defaults apply only while the URL sets none of the table's filters, as when the list first opens. Removing every chip sends an empty `filter[]`, which keeps the defaults off, and **Reset** restores them. A ternary filter's `Default` takes a `bool`. A select filter's takes an option's value, or a slice of them for a multiple filter, each as its text, as `fmt.Sprint` writes it and as `EnumOptions` writes an option's value. An on and off query filter's `Default()` takes nothing. Date filters, form filters and custom filters have no default.

[`SelectFilter.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/table#SelectFilter.Default)

## Hidden columns take their filters

A column that `Hidden` leaves out of the table takes the filters of its column with it. So does a column that `VisibleFor` withholds from the user, on each request, before the list reads its query string. A value in the URL can't restore a filter that the user doesn't have.

## Testing

Visit the list with the filters' values in its query string, a relationship's filter by its related record's key, and assert both the records it shows and those it leaves out with `halogentest`'s [table assertions](https://pkg.go.dev/halogenhq.dev/halogen/halogentest), which read the list page's records by route key. `AssertTableFilterExists` asserts that the table offers a filter, by the name it reads from the URL:

::include[../../../go/examples/shop/docs/tables/filter-basics/tests/products_test.go#tables/filter-basics/3]{meta='title="tests/products_test.go"'}

## See also

- Reference: [TernaryFilter](ternary-filter.md)
- Reference: [QueryFilter](query-filter.md)
- Reference: [Query strings and saved-view state](../../shared/records.md#query)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
