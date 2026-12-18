---
title: QueryBuilder
description: Let users combine rules on typed fields and relationships into groups, within the rule count and nesting depth that you set.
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

`QueryBuilder` is a filter in which users combine rules on the fields and relationships that you choose for a table.

## Usage

Pass `orderSegment(o)` to `Filters` in the orders resource's table function. The team can build rules on the shipping country, the status, the placement and shipment dates, gift wrapping and the order's items. `EnumOptions` gives the status choices.

::include[../../../go/examples/shop/admin/order_segment.go#tables/query-builder/1]{meta='title="admin/order_segment.go"'}

In the editor, **Add rule** adds a rule on one of the constraints, with a condition and a value. The rules of a group must all match. **Add “or” groups** adds a block of groups, which accepts a record when at least one of its groups matches. Each condition has its opposite in the editor, such as **contains** and **doesn’t contain**.

**Binds to:** pointers to fields and relationships of the probe that the table's function receives.

**Checked at boot:** each pointer, and whether the constraint compares its field's type. Shop keeps order numbers as text, so a number constraint on `&o.Number` stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the builder query builder: a number constraint can't compare the number column, whose type is string
```

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Allowed constraints](#constraints) | `Constraints` | `...table.Constraint` | Chooses the fields and relationships that rules may constrain. |
| [Rule limit](#max_rules) | `MaxRules` | `int`, 1 to 100 | Caps the number of rules. |
| [Nesting limit](#max_depth) | `MaxDepth` | `int`, 1 to 5 | Caps the depth of nested groups. |

The [options of every filter](filter-basics.md#every-filters-options), `Label`, `Name` and `AlwaysVisible`, name and label the builder and keep it in view. Its name is `builder` unless `Name` sets another.

### Allowed constraints [#constraints]

[`Constraints`](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryBuilder.Constraints) takes constraints of any types and adds them after those of an earlier call. Two constraints with one name stop the boot with `the builder query builder has two constraints named status: keep one`. A user from whom a [column is withheld](filter-basics.md#hidden-columns-take-their-filters) sees no constraint on it, nor on a belongs-to relationship whose foreign key it is, and the server ignores rules on them.

### Rule limit [#max_rules]

[`MaxRules`](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryBuilder.MaxRules) caps the rules of the whole tree, those inside **or** blocks included. At the limit, the editor disables **Add rule** and says so, and the server ignores a longer tree. The default is 100. Another value stops the boot with `a query builder takes from 1 to 100 rules, not 0`.

### Nesting limit [#max_depth]

[`MaxDepth`](https://pkg.go.dev/halogenhq.dev/halogen/table#QueryBuilder.MaxDepth) counts the top group as one level, and each **or** block's groups one level deeper. The default is 5, and a limit of 1 offers no **or** block. This product filter takes ten rules in all and one level of **or** blocks.

::include[../../../go/examples/shop/docs/tables/query-builder/admin/segments.go#tables/query-builder/3]{meta='title="admin/products.go"'}

A depth outside 1 to 5 stops the boot with `a query builder nests from 1 to 5 levels, not 6`.

## Constraint types [#constraints-1]

Each constraint takes a pointer to a field or a relationship and offers the operators that suit its type. Each takes `Label`, words or an `i18n.Label` in the request's locale, and without it, the editor names the constraint after its column or relationship in sentence case.

| Constraint | Takes | Operators, as the URL names them |
|---|---|---|
| `table.NewTextConstraint` | A `string` field, or a pointer to one | `contains`, `starts_with`, `ends_with`, `equals`, and `is_filled` on a pointer |
| `table.NewNumberConstraint` | An integer or floating-point field, or a pointer to one | `is_min`, `is_max`, `equals`, and `is_filled` after `Nullable` |
| `table.NewDateConstraint` | A `time.Time` or `date.Date` field, or a pointer to one | `is_after`, `is_before`, `is_date`, `is_month`, `is_year`, and `is_filled` on a pointer |
| `table.NewBooleanConstraint` | A `bool` field | `is_true` |
| `table.NewSelectConstraint` | Any field | `is`, and `is_filled` after `Nullable` |
| `table.NewRelationshipConstraint` | A relationship field | `is_filled` |

Each operator has its inverse, the operator followed by `.inverse`, such as `contains.inverse`. A record whose column holds `NULL` matches neither a comparison nor its inverse.

On text, number and date constraints, `Operators` offers some of the `schema.QueryOperator` values alone, in the order given. One that the field can't take stops the boot, as `the email constraint can't offer is_filled` does on a `string` field.

### Text constraints [#textconstraint]

[`NewTextConstraint`](https://pkg.go.dev/halogenhq.dev/halogen/table#NewTextConstraint) compares text by substring, prefix or suffix, whatever its case, or by equality. A rule's text is trimmed, and it can't be blank or longer than 1,000 characters.

For a customer's email, offer a domain's suffix and an exact address, with operators from `halogenhq.dev/halogen/schema`.

::include[../../../go/examples/shop/docs/tables/query-builder/admin/segments.go#tables/query-builder/4]{meta='title="admin/customers.go"'}

### Number constraints [#numberconstraint]

[`NewNumberConstraint`](https://pkg.go.dev/halogenhq.dev/halogen/table#NewNumberConstraint) compares an integer or a floating-point number with the rule's: at least, at most or equal. A `numeric.Decimal` isn't one, so the orders' total takes no number constraint. `Nullable` offers **is filled** on a pointer field.

### Date constraints [#dateconstraint]

[`NewDateConstraint`](https://pkg.go.dev/halogenhq.dev/halogen/table#NewDateConstraint) compares a date with a day, `YYYY-MM-DD`, before, on or after it, or with a month, `YYYY-MM`, or a year. As with a [date filter](date-filter.md), a `time.Time`'s day is the request's time zone's, and a `date.Date` keeps its calendar day.

### Boolean constraints [#booleanconstraint]

[`NewBooleanConstraint`](https://pkg.go.dev/halogenhq.dev/halogen/table#NewBooleanConstraint) keeps the records whose field is true, and its inverse those whose field is false. On the products list, the featured flag reads as **On the home page**.

::include[../../../go/examples/shop/docs/tables/query-builder/admin/segments.go#tables/query-builder/5]{meta='title="admin/products.go"'}

### Choice constraints [#selectconstraint]

[`NewSelectConstraint`](https://pkg.go.dev/halogenhq.dev/halogen/table#NewSelectConstraint) keeps the records whose field holds one of the rule's choices. `Options` sets the choices, each from `form.Option(value, label)`, and `EnumOptions` sets an enum's constants, each labelled by its `Label` method. A catalog's label reads in the request's locale. The orders example offers every `models.OrderStatus`. A value that isn't one of the options, or doesn't decode as the field's type, is invalid, which [voids the whole tree](#the-rules-in-the-url). `Nullable` offers **is filled** on a pointer field.

### Relationship constraints [#relationshipconstraint]

[`NewRelationshipConstraint`](https://pkg.go.dev/halogenhq.dev/halogen/table#NewRelationshipConstraint) takes a relationship, such as `&o.Items`, and keeps the records that it relates a record to, which the editor reads as **has any**. Its inverse, **has none**, finds the orders without items.

## The rules in the URL

The query string numbers the rules under `filter[builder]`, by their positions. An **or** block holds its groups under `or`, each group numbered and its rules numbered within it. These rules keep the gift-wrapped orders that are either cancelled or not shipped.

```text
filter[builder][0][constraint]=gift_wrap&filter[builder][0][operator]=is_true
filter[builder][1][or][0][0][constraint]=status&filter[builder][1][or][0][0][operator]=is&filter[builder][1][or][0][0][value][]=cancelled
filter[builder][1][or][1][0][constraint]=shipped_at&filter[builder][1][or][1][0][operator]=is_filled.inverse
```

The editor keeps a rule without its value on screen and out of the URL. The server reads the whole tree or none of it: an unknown constraint, an operator that the constraint doesn't offer, a value that the operator can't read, or a tree beyond the rule or depth limit leaves the list unfiltered by the builder. The resource's scope and the other filters still apply.

## Testing

Shop's registered orders resource has the usage sample's **Segment** filter. This [test](../testing/tables.md) requests the list with `is_filled.inverse` on `shipped_at`, which keeps the waiting order and leaves out the shipped one. Each order is found by its number, so no other page of the list hides it.

::include[../../../go/examples/shop/docs/tables/query-builder/tests/orders_test.go#tables/query-builder/7]{meta='title="tests/orders_test.go"'}

Test a nested group and a malformed rule beside a valid one too, and check that the malformed tree leaves the list unfiltered by the builder.

## See also

- How-to: [Lay out filters](filter-layout.md)
- How-to: [Save and share views](saved-views.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test tables](../testing/tables.md)
