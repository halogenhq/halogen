---
title: Query Builder
description: Let your team build a filter from rules they choose and combine.
---

## Introduction [#query-builder]

A query builder is a [filter](filters.md) that your team puts together from rules. You decide which fields they may use by passing a list of constraints to the :rust[`constraints`]:go[`Constraints`]:php[`constraints`] method:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/filters/query-builder-1]{meta='title="src/admin/resources/orders.rs" preview="The open Filters panel with two rules, Ships to starts with United and Status isn’t Cancelled, above the Add rule and Add “or” groups buttons."'}

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/resource.go#tables/filters/query-builder-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Tables/QueryBuilder/OrderResource.php#tables/filters/query-builder-1]{meta='title="app/Admin/OrderResource.php"'}

Each rule has a field, a comparison and, when it needs one, a value. A record must match every rule to stay in the table.

To accept one thing or another, your team may press **Add “or” groups**. Each group holds its own rules, and a record needs to match only one of the groups.

The filter is called **Builder** unless you give it a :rust[`label`]:go[`Label`]:php[`label`]. A constraint may have a label too, as above. If a table has two query builders, give one another :rust[`name`]:go[`Name`]:php[`name`], as you do for [two filters on one column](filters.md#using-a-column-twice).

If a rule in the URL isn't valid, the query builder doesn't filter the table at all, and a notice names it.

## Text constraint

A text constraint checks what a value contains, starts with, ends with or equals:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/query-builder/text]{meta='title="src/admin/resources/customers.rs" preview="An Email rule with its comparisons open: contains, doesn’t contain, starts with, doesn’t start with, ends with, doesn’t end with and equals."'}

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/query-builder/text]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/query-builder.php#tables/query-builder/text]{meta='title="app/Admin/CustomerResource.php"'}

Every comparison comes with its opposite, such as **doesn't contain**, which also finds the records without a value. :rust[Capital letters don't matter, except that **equals** follows your database's own rules.]:go[Capital letters don't matter, except that **equals** follows your database's own rules.]:php[Capital letters and accents don't matter.]:rust[ If the column may be `null`, your team can also ask whether it is filled or blank.]:go[ If the column may be `null`, your team can also ask whether it is filled or blank.]

### Choosing the comparisons

If some comparisons don't help your team, you may list the ones to offer using :rust[`operators`]:go[`Operators`]:php[`operators`]. They appear in the order you give:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/filters/query-builder-4]{meta='title="src/admin/resources/customers.rs" preview="An Email rule offering ends with, doesn’t end with, equals and doesn’t equal."'}

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/filters/query-builder-4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/query-builder.php#tables/filters/query-builder-4]{meta='title="app/Admin/CustomerResource.php"'}

This works on text, number and date constraints. :rust[Each has its own list: `TextOperator`, `NumberOperator` and `DateOperator`.]:go[The names start with `schema.QueryOperator`, and the panel won't start if one doesn't fit the constraint.]:php[The panel won't start if a `QueryOperator` doesn't fit the constraint.]

## Number constraint

A number constraint sets the lowest or highest value to accept, or asks for an exact one:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/query-builder/number]{meta='title="src/admin/resources/products.rs" preview="A Stock rule with its comparisons open."'}

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/query-builder/number]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/query-builder.php#tables/query-builder/number]{meta='title="app/Admin/ProductResource.php"'}

It takes any number column, decimals included.

## Date constraint

A date constraint finds records after or before a day, on that day, in a month or year, or in a range that moves with today, such as the last seven days:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/query-builder/date]{meta='title="src/admin/resources/orders.rs" preview="A Placed rule with its comparisons open, from is after to isn’t in the range."'}

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/query-builder/date]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/query-builder.php#tables/query-builder/date]{meta='title="app/Admin/OrderResource.php"'}

:::rust
If the column may be `null`, your team can also ask whether the date is filled or blank.
:::

:::go
If the column may be `null`, your team can also ask whether the date is filled or blank.
:::

## Boolean constraint

A boolean constraint asks whether a column is true or false:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/filters/query-builder-5]{meta='title="src/admin/resources/products.rs" preview="A Home page rule set to is true, with Studio Headphones in the list behind it."'}

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/filters/query-builder-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/query-builder.php#tables/filters/query-builder-5]{meta='title="app/Admin/ProductResource.php"'}

## Select constraint

A select constraint offers the values and labels you pass to :rust[`options`]:go[`Options`]:php[`options`]. Your team may choose more than one, and a record matches if it has any of them:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/query-builder/select]{meta='title="src/admin/resources/orders.rs" preview="A Status rule set to is Waiting for payment, with order 10265 in the list behind it."'}

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/query-builder/select]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/query-builder.php#tables/query-builder/select]{meta='title="app/Admin/OrderResource.php"'}

If the column holds an [enum](../resources/enums.md), you may offer all of its values :rust[by passing `OrderStatus::options()`, as the first example does]:go[using `EnumOptions`, as the first example does]:php[using `SelectConstraint::enum`, as the first example does].

## Relationship constraint

A relationship constraint asks whether a record has any related records. Here, your team can find customers who have never ordered:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/query-builder/relationship]{meta='title="src/admin/resources/customers.rs" preview="An Orders rule offering has any and has none, with has none chosen and Yuki Tanaka in the list behind it."'}

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/query-builder/relationship]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/query-builder.php#tables/query-builder/relationship]{meta='title="app/Admin/CustomerResource.php"'}

## Finding empty values

:rust[Text and date constraints notice when a column may be `null`. For a number or a select, add the `nullable` method]:go[Text and date constraints notice when a column may be `null`. For a number or a select, add the `Nullable` method]:php[If a column may be `null`, add the `nullable` method to its constraint] to offer **is filled** and **is blank**:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/query-builder/nullable]{meta='title="src/admin/resources/customers.rs" preview="A Region rule offering is, isn’t, is filled and is blank, with is blank chosen and Poppy Turner in the list."'}

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/query-builder/nullable]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/tables/query-builder.php#tables/query-builder/nullable]{meta='title="app/Admin/CustomerResource.php"'}

A record without a value also matches **isn't** on a select, **doesn't equal**, and the opposite of every text comparison. A customer without a region is found by **Region isn't California**. To leave those customers out, your team adds a second rule, **Region is filled**.

The opposites that compare with a bound or a date, such as **is less than** and **isn't on**, leave out the records without a value. So does **is false**.

## Limiting the rules

By default, a query builder accepts 100 rules, with groups up to five levels deep. A long list of rules makes a slow query, so you may lower both limits using :rust[`max_rules` and `max_depth`]:go[`MaxRules` and `MaxDepth`]:php[`maxRules` and `maxDepth`]:

::include[../../rust/examples/shop/docs/tables-filters/src/filters/query_builder.rs#tables/filters/query-builder-3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/filters/query-builder/admin/segments.go#tables/filters/query-builder-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/query-builder.php#tables/filters/query-builder-3]{meta='title="app/Admin/ProductResource.php"'}

Neither limit can be zero or higher than its default. With a depth of one, there are no "or" groups.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Fields | `constraints` | `Constraints` | `constraints` | Choose what your team may write rules about. |
| Label | `label` | `Label` | `label` | Name the query builder or a constraint. |
| URL name | `name` | `Name` | `name` | Tell two query builders apart. |
| Limits | `max_rules`, `max_depth` | `MaxRules`, `MaxDepth` | `maxRules`, `maxDepth` | Lower the number of rules or of nested levels. |
| Text | `TextConstraint` | `NewTextConstraint` | `TextConstraint` | Compare part or all of a text. |
| Number | `NumberConstraint` | `NewNumberConstraint` | `NumberConstraint` | Compare with a number. |
| Date | `DateConstraint` | `NewDateConstraint` | `DateConstraint` | Compare with a day, a month, a year or a range such as the last seven days. |
| Boolean | `BooleanConstraint` | `NewBooleanConstraint` | `BooleanConstraint` | Ask whether a value is true. |
| Select | `SelectConstraint`, `options` | `NewSelectConstraint`, `Options`, `EnumOptions` | `SelectConstraint`, `options`, `SelectConstraint::enum` | Compare with values from a list. |
| Relationship | `RelationshipConstraint` | `NewRelationshipConstraint` | `RelationshipConstraint` | Ask whether related records exist. |
| Comparisons | `operators` | `Operators` | `operators` | Choose the comparisons for text, numbers or dates. |
| Empty values | `nullable` | `Nullable` | `nullable` | Add **is filled** and **is blank** to a constraint. |

A query builder is a filter, so you may also keep it [in view](filters.md#keeping-a-filter-in-view).
