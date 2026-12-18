---
title: QueryBuilder
description: Let users compose bounded rule trees from typed column and relationship constraints.
type: reference
related:
  - tables/filter-basics
  - tables/filter-layout
  - tables/saved-views
  - testing/tables
prerequisites:
  - tables
filament: QueryBuilder
---

`QueryBuilder` lets users combine conditions on the columns and relations you choose for a table.

## Usage

Give `OrderResource` a **Segment** filter. The list displays the order number, but staff can build rules on the shipping country, order total, status, placement and shipment dates, and order items. `HasOptions` supplies the status choices.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_builder.rs#tables/query-builder/1]{meta='title="src/admin/resources/orders.rs"'}

Rules in a group must all match. An **or** block accepts a record when at least one of its groups matches.

**Binds to:** the columns and relations of the table's model.

**Compiles only on:** values supported by each constraint. `Order::total` satisfies `Numeric`. The string in `Order::number` doesn't.

<details>
<summary>A <code>NumberConstraint</code> on a text column</summary>

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `std::string::String`
  --> src/admin/resources/orders.rs:18:78
   |
18 |             .filters((QueryBuilder::new().constraints((NumberConstraint::new(Order::number),)),))
   |                                                        --------------------- ^^^^^^^^^^^^^ this column isn't a number
   |                                                        |
   |                                                        required by a bound introduced by this call
   |
   = help: the trait `halogen::Numeric` is not implemented for `std::string::String`
   = note: `min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Allowed constraints](#constraints) | `constraints` | a tuple, array or `Vec` of constraints | Chooses the fields and relations users can query. |
| [Rule limit](#max_rules) | `max_rules` | `u32`, 1 to 100 | Caps the total number of rules. |
| [Nesting limit](#max_depth) | `max_depth` | `u32`, 1 to 5 | Limits nested groups. |

Use the [shared filter options](filter-basics.md) to name and position the editor.

### Allowed constraints [#constraints]

`QueryBuilder::constraints` appends to the available rules. A tuple mixes up to 16 constraints. Arrays and vectors hold a single type. A repeated constraint name panics during construction.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.constraints)

### Rule limit [#max_rules]

`max_rules` counts nested rules too. Both the editor and server enforce the limit. The default is 100. An invalid declaration panics with `a query builder takes from 1 to 100 rules`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.max_rules)

### Nesting limit [#max_depth]

`max_depth` counts the top level as one. A limit of one excludes **or** blocks. This status filter accepts ten rules in all and allows one level of **or** blocks.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_builder.rs#tables/query-builder/3]

An invalid depth panics with `a query builder nests from 1 to 5 levels`.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.max_depth)

## Constraint types [#constraints-1]

Each constraint supplies operators suited to its type. The inverse of an operator reverses its condition. Use `label` for a literal or catalog key. Otherwise Halogen converts the column or relation name to sentence case.

### Text constraints [#textconstraint]

`TextConstraint` offers substring, prefix, suffix and equality tests. Optional text also offers **is filled**. Values must fit the search limit after trimming and can't be blank.

For a customer email, use `TextOperator` to offer a domain suffix or an exact address, in that order. An empty operator list or a null check on required text fails at construction.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_builder.rs#tables/query-builder/4]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextConstraint.html)

### Number constraints [#numberconstraint]

`NumberConstraint` compares a value for equality or against upper and lower bounds. Choose the operations with `NumberOperator`. Call `nullable()` to offer **is filled** on an optional number.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.NumberConstraint.html)

### Date constraints [#dateconstraint]

Use `DateOperator` for comparisons before, on or after a day, or within a month or year. A nullable shipment time also supports **is filled**. As with [DateFilter](date-filter.md), timestamps use the request's time zone. Civil values keep their stored dates and times.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.DateConstraint.html)

### Boolean constraints [#booleanconstraint]

For the products list, give `Product::featured` the label **On the home page**. `BooleanConstraint` tests a required boolean for true. Its inverse finds false values.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_builder.rs#tables/query-builder/5]

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.BooleanConstraint.html)

### Choice constraints [#selectconstraint]

`SelectConstraint::options` takes value and label pairs, where a label is words or a catalog's key, which reads in the request's locale. The orders example restricts membership tests to the declared statuses. Unlisted values can't form rules. Use `nullable()` to offer **is filled**.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.SelectConstraint.html)

### Relationship constraints [#relationshipconstraint]

`RelationshipConstraint` checks for at least one related record. The inverse of the items constraint finds orders with no items.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.RelationshipConstraint.html)

## The rules in the URL

The URL numbers rules under `filter[builder]`. Append `.inverse` to reverse an operator. The following rules require a total of at least 500 and either a cancelled status or an empty shipment time.

```text
filter[builder][0][constraint]=total&filter[builder][0][operator]=is_min&filter[builder][0][value]=500
filter[builder][1][or][0][0][constraint]=status&filter[builder][1][or][0][0][operator]=is&filter[builder][1][or][0][0][value][]=cancelled
filter[builder][1][or][1][0][constraint]=shipped_at&filter[builder][1][or][1][0][operator]=is_filled.inverse
```

Unfinished rules stay in the editor. Halogen removes withheld constraints before building the query. An unknown constraint, unsupported operator, invalid value or exceeded limit discards the whole builder filter.

## Testing

On a registered orders resource with the **Segment** filter, pass the numbered tree to `filter_named`. The test uses `is_filled.inverse` on `shipped_at`. It expects the waiting order and excludes the order with a shipment timestamp.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/query_builder.rs#tables/query-builder/7]{meta='title="tests/orders.rs"'}

Also [test](../testing/tables.md) a nested group and a malformed rule alongside a valid rule. Check that the invalid tree leaves the list unrestricted by this filter.

## See also

- How-to: [Lay out filters](filter-layout.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
