---
title: QueryBuilder
description: Let users combine rules on typed columns and relations into groups, within the rule count and nesting depth that you set.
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

`QueryBuilder` is a filter in which users combine rules on the columns and relations that you choose for a table.

## Usage

Give `OrderResource` a **Segment** filter. The list shows the order number, and the team can build rules on the shipping country, the total, the status, the placement and shipment dates, and the order's items. `HasOptions` gives the status choices.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_builder.rs#tables/query-builder/1]{meta='title="src/admin/resources/orders.rs"'}

In the editor, **Add rule** adds a rule on one of the constraints, with a condition and a value. The rules of a group must all match. **Add “or” groups** adds a block of groups, which accepts a record when at least one of its groups matches. Each condition has its opposite in the editor, such as **contains** and **doesn’t contain**.

**Binds to:** the columns and relations of the table's model.

**Compiles only on:** a column whose type the constraint compares. `Order::total` is a `Decimal`, which `NumberConstraint` takes, and the text in `Order::number` isn't:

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
| [Allowed constraints](#constraints) | `constraints` | A tuple, array or `Vec` of constraints | Chooses the columns and relations that rules may constrain. |
| [Rule limit](#max_rules) | `max_rules` | `u32`, 1 to 100 | Caps the number of rules. |
| [Nesting limit](#max_depth) | `max_depth` | `u32`, 1 to 5 | Caps the depth of nested groups. |

The [options of every filter](filter-basics.md#every-filters-options) name and label the builder and keep it in view. Its name is `builder` unless `name` sets another.

### Allowed constraints [#constraints]

`QueryBuilder::constraints` adds constraints after those of an earlier call. A tuple mixes up to 16 constraints of any types, and an array or a `Vec` holds one type. Two constraints with one name panic as the panel boots. A user from whom a [column is withheld](filter-basics.md#hidden-columns-take-their-filters) sees no constraint on it, and the server ignores rules on it.

[`constraints` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.constraints)

### Rule limit [#max_rules]

`max_rules` caps the rules of the whole tree, those inside **or** blocks included. At the limit, the editor disables **Add rule** and says so, and the server ignores a longer tree. The default is 100. Another value panics as the panel boots with `a query builder takes from 1 to 100 rules`.

[`max_rules` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.max_rules)

### Nesting limit [#max_depth]

`max_depth` counts the top group as one level, and each **or** block's groups one level deeper. The default is 5, and a limit of 1 offers no **or** block. This status filter takes ten rules in all and one level of **or** blocks.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_builder.rs#tables/query-builder/3]

A depth outside 1 to 5 panics as the panel boots with `a query builder nests from 1 to 5 levels`.

[`max_depth` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.QueryBuilder.html#method.max_depth)

## Constraint types [#constraints-1]

Each constraint takes a column or a relation and offers the operators that suit its type. Each takes `label`, words or a [catalog's key](../../panels/languages.md#label-your-own-fields-from-a-catalog) in the request's locale, and without it, the editor names the constraint after its column or relation in sentence case.

| Constraint | Takes | Operators, as the URL names them |
|---|---|---|
| `TextConstraint` | A `String` column, or an `Option` of one | `contains`, `starts_with`, `ends_with`, `equals`, and `is_filled` on an `Option` |
| `NumberConstraint` | An integer, `f32`, `f64` or `Decimal` column, or an `Option` of one | `is_min`, `is_max`, `equals`, and `is_filled` after `nullable` |
| `DateConstraint` | A `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one | `is_after`, `is_before`, `is_date`, `is_month`, `is_year`, and `is_filled` on an `Option` |
| `BooleanConstraint` | A `bool` column | `is_true` |
| `SelectConstraint` | A column that a [select filter](select-filter.md) takes | `is`, and `is_filled` after `nullable` |
| `RelationshipConstraint` | A relation of the model | `is_filled` |

Each operator has its inverse, the operator followed by `.inverse`, such as `contains.inverse`. A record whose column holds `null` matches neither a comparison nor its inverse.

### Text constraints [#textconstraint]

`TextConstraint` compares text by substring, prefix or suffix, whatever its case, or by equality. A rule's text is trimmed, and it can't be blank or longer than 1,000 characters.

`operators` offers some of the operators alone, in the order given. For a customer's email, offer a domain's suffix and an exact address. An empty list, or `TextOperator::IsFilled` on a column that holds no `null`, panics as the panel boots.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_builder.rs#tables/query-builder/4]

[`TextConstraint` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextConstraint.html)

### Number constraints [#numberconstraint]

`NumberConstraint` compares a number with the rule's: at least, at most or equal. `NumberOperator` chooses among them with `operators`, and `nullable` offers **is filled** on an `Option` column.

[`NumberConstraint` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.NumberConstraint.html)

### Date constraints [#dateconstraint]

`DateConstraint` compares a date with a day, `YYYY-MM-DD`, before, on or after it, or with a month, `YYYY-MM`, or a year. `DateOperator` chooses among them with `operators`. As with a [date filter](date-filter.md), a timestamp's day is the request's time zone's, and a civil date or date and time keeps its stored day.

[`DateConstraint` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.DateConstraint.html)

### Boolean constraints [#booleanconstraint]

`BooleanConstraint` keeps the records whose column is true, and its inverse those whose column is false. On the products list, `Product::featured` reads as **On the home page**.

::include[../../../rust/examples/shop/docs/tables-filters/src/query_builder.rs#tables/query-builder/5]

[`BooleanConstraint` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.BooleanConstraint.html)

### Choice constraints [#selectconstraint]

`SelectConstraint` keeps the records whose column holds one of the rule's choices. `options` sets the choices as `(value, label)` pairs, a value a string, a number or a boolean, a label words or a catalog's key, which reads in the request's locale. The orders example offers the statuses of `OrderStatus::options()`. A value that isn't one of the options, or doesn't decode as the column's type, is invalid, which [voids the whole tree](#the-rules-in-the-url). `nullable` offers **is filled** on an `Option` column.

[`SelectConstraint` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.SelectConstraint.html)

### Relationship constraints [#relationshipconstraint]

`RelationshipConstraint` takes a relation, such as `Order::items`, and keeps the records that it relates a record to, which the editor reads as **has any**. Its inverse, **has none**, finds the orders without items.

[`RelationshipConstraint` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.RelationshipConstraint.html)

## The rules in the URL

The query string numbers the rules under `filter[builder]`, by their positions. An **or** block holds its groups under `or`, each group numbered and its rules numbered within it. These rules keep the orders whose total is at least 500 and that are either cancelled or not shipped.

```text
filter[builder][0][constraint]=total&filter[builder][0][operator]=is_min&filter[builder][0][value]=500
filter[builder][1][or][0][0][constraint]=status&filter[builder][1][or][0][0][operator]=is&filter[builder][1][or][0][0][value][]=cancelled
filter[builder][1][or][1][0][constraint]=shipped_at&filter[builder][1][or][1][0][operator]=is_filled.inverse
```

The editor keeps a rule without its value on screen and out of the URL. The server reads the whole tree or none of it: an unknown constraint, an operator that the constraint doesn't offer, a value that the operator can't read, or a tree beyond the rule or depth limit leaves the list unfiltered by the builder. The resource's scope and the other filters still apply.

## Testing

Shop's registered orders resource has a **Segment** filter with the same date constraints. This [test](../testing/tables.md) passes it a numbered tree through `filter_named`. The rule `is_filled.inverse` on `shipped_at` keeps the waiting order and leaves out the order with a shipment time. Each order is found by its number, so no other page of the list hides it.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/query_builder.rs#tables/query-builder/7]{meta='title="tests/orders.rs"'}

Test a nested group and a malformed rule beside a valid one too, and check that the malformed tree leaves the list unfiltered by the builder.

## See also

- How-to: [Lay out filters](filter-layout.md)
- How-to: [Save and share views](saved-views.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
