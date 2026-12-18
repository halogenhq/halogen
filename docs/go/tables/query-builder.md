---
title: QueryBuilder
description: Let staff combine rules on fields and relationships while you choose the allowed operators, rule count and nesting depth.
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

`QueryBuilder` gives the team a filter where they can combine conditions, such as orders going to Canada that still need shipping.

## Usage

Pass `orderSegment(o)` to `Filters` inside the orders resource's table function. Each group requires all its rules to match. An **or** block accepts a match in any one of its groups.

::include[../../../go/examples/shop/admin/order_segment.go#tables/query-builder/1]{meta='title="admin/order_segment.go"'}

**Binds to:** pointers to fields and relationships on the table's model probe.

**Checked at boot:** the panel resolves each pointer and checks the field type against the constraint. Shop stores order numbers as text. A number constraint on `&o.Number` gives this error.

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the builder query builder: a number constraint can't compare the number column, whose type is string
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Allowed constraints](#constraints) | `Constraints` | `...table.Constraint` | Adds fields and relationships to the editor. |
| [Rule limit](#max_rules) | `MaxRules` | `int` | Bounds the number of rules across all groups. |
| [Nesting limit](#max_depth) | `MaxDepth` | `int` | Bounds the levels of nested groups. |

The shared [filter options](filter-basics.md) include `Label`, `Name` and `AlwaysVisible`. The default filter name is `builder`.

### Allowed constraints [#constraints]

[Constraints](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryBuilder.Constraints) accepts different constraint types together. Repeated calls append to the list. Duplicate names fail at boot. Halogen removes constraints on withheld columns before presenting the choices or applying the rules.

### Rule limit [#max_rules]

[MaxRules](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryBuilder.MaxRules) accepts 1 to 100 and defaults to 100. Each rule inside an **or** block counts toward the same total. Both the editor and the server use the limit.

### Nesting limit [#max_depth]

[MaxDepth](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryBuilder.MaxDepth) accepts 1 to 5 and defaults to 5. The outer group counts as one. Set 1 to allow only a single group. This product filter allows ten rules and one level of alternatives.

::include[../../../go/examples/shop/docs/tables/query-builder/admin/segments.go#tables/query-builder/3]{meta='title="admin/products.go"'}

## Constraint types [#constraints-1]

Use `Label` to replace a heading derived from the field or relationship name. On text, number and date constraints, pass `schema.QueryOperator` values to `Operators` to choose a subset and its order. The panel checks the operators at boot.

### Text constraints [#textconstraint]

[NewTextConstraint](https://pkg.go.dev/halogenhq.dev/halogen/table#NewTextConstraint) offers contains, starts with, ends with and equality. A nullable string also offers **is filled**. The server trims the value and accepts up to 1,000 characters.

To find a customer's company by email domain or look up one address, use these operators from `halogenhq.dev/halogen/schema`.

::include[../../../go/examples/shop/docs/tables/query-builder/admin/segments.go#tables/query-builder/4]{meta='title="admin/customers.go"'}

### Number constraints [#numberconstraint]

[NewNumberConstraint](https://pkg.go.dev/halogenhq.dev/halogen/table#NewNumberConstraint) compares integer and floating-point fields. Use equality, an inclusive minimum or an inclusive maximum. On a nullable number, call `Nullable` to offer **is filled**.

### Date constraints [#dateconstraint]

[NewDateConstraint](https://pkg.go.dev/halogenhq.dev/halogen/table#NewDateConstraint) matches a day, month or year and offers comparisons before or after a day. A `time.Time` falls within the day in the request's time zone, as in [DateFilter](date-filter.md). A `date.Date` keeps its calendar day.

### Boolean constraints [#booleanconstraint]

[NewBooleanConstraint](https://pkg.go.dev/halogenhq.dev/halogen/table#NewBooleanConstraint) offers a true comparison. Its inverse finds products whose flag is false.

::include[../../../go/examples/shop/docs/tables/query-builder/admin/segments.go#tables/query-builder/5]{meta='title="admin/products.go"'}

### Choice constraints [#selectconstraint]

Pass the allowed options to [NewSelectConstraint](https://pkg.go.dev/halogenhq.dev/halogen/table#NewSelectConstraint) through `Options`, each from `form.Option(value, label)`, or an enum's constants through `EnumOptions`, which labels each by its `Label` method. A catalog's label reads in the request's locale. The value must belong to the offered choices and decode as the field's type. Use `Nullable` for **is filled** on a nullable choice.

### Relationship constraints [#relationshipconstraint]

[NewRelationshipConstraint](https://pkg.go.dev/halogenhq.dev/halogen/table#NewRelationshipConstraint) tests whether the relationship has at least one record. The inverse of the orders example's `items` constraint finds orders with no lines.

## The rules in the URL

The filter name and rule position identify each rule. The operator suffix `.inverse` reverses the comparison. This query keeps orders that have no shipment timestamp.

```text
filter[builder][0][constraint]=shipped_at&filter[builder][0][operator]=is_filled.inverse
```

An **or** block adds the group and rule positions. For example, `filter[builder][1][or][0][0][constraint]` names the first rule in the first alternative at position 1.

Incomplete rules stay out of the URL. An unknown constraint, unsupported operator, invalid value or exceeded limit makes the server discard the whole builder filter. The resource's scope and other filters still apply.

## Testing

Search for each order by its number so pagination can't hide a matching record. The same inverse rule should keep the waiting order and exclude the shipped one.

::include[../../../go/examples/shop/docs/tables/query-builder/tests/orders_test.go#tables/query-builder/7]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Lay out filters](filter-layout.md)
- How-to: [Save and share views](saved-views.md)
- Reference: [QueryFilter](query-filter.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
