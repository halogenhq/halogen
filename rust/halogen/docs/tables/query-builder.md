# Query Builder

Let your team build a filter from rules they choose and combine.

## Introduction

A query builder is a [filter](filters.md) that your team puts together from rules. You decide which fields they may use by passing a list of constraints to the `constraints` method:

```rs title="src/admin/resources/orders.rs" preview="The open Filters panel with two rules, Ships to starts with United and Status isn’t Cancelled, above the Add rule and Add “or” groups buttons."
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use halogen::table::{
    DateConstraint, QueryBuilder, SelectConstraint, Table, TextColumn, TextConstraint,
};

use crate::models::{Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns([TextColumn::new(Order::number)])
            .filters([QueryBuilder::new().label("Rules").constraints((
                TextConstraint::new(Order::shipping_country).label("Ships to"),
                SelectConstraint::new(Order::status).options(OrderStatus::options()),
                DateConstraint::new(Order::placed_at).label("Placed"),
            ))])
    }
}
```

Each rule has a field, a comparison and, when it needs one, a value. A record must match every rule to stay in the table.

To accept one thing or another, your team may press **Add “or” groups**. Each group holds its own rules, and a record needs to match only one of the groups.

The filter is called **Builder** unless you give it a `label`. A constraint may have a label too, as above. If a table has two query builders, give one another `name`, as you do for [two filters on one column](filters.md#using-a-column-twice).

If a rule in the URL isn't valid, the query builder doesn't filter the table at all, and a notice names it.

## Text constraint

A text constraint checks what a value contains, starts with, ends with or equals:

```rs title="src/admin/resources/customers.rs" preview="An Email rule with its comparisons open: contains, doesn’t contain, starts with, doesn’t start with, ends with, doesn’t end with and equals."
TextConstraint::new(Customer::email),
```

Every comparison comes with its opposite, such as **doesn't contain**, which also finds the records without a value. Capital letters don't matter, except that **equals** follows your database's own rules. If the column may be `null`, your team can also ask whether it is filled or blank.

### Choosing the comparisons

If some comparisons don't help your team, you may list the ones to offer using `operators`. They appear in the order you give:

```rs title="src/admin/resources/customers.rs" preview="An Email rule offering ends with, doesn’t end with, equals and doesn’t equal."
TextConstraint::new(Customer::email)
    .operators([TextOperator::EndsWith, TextOperator::Equals]),
```

This works on text, number and date constraints. Each has its own list: `TextOperator`, `NumberOperator` and `DateOperator`.

## Number constraint

A number constraint sets the lowest or highest value to accept, or asks for an exact one:

```rs title="src/admin/resources/products.rs" preview="A Stock rule with its comparisons open."
NumberConstraint::new(Product::stock),
```

It takes any number column, decimals included.

## Date constraint

A date constraint finds records after or before a day, on that day, in a month or year, or in a range that moves with today, such as the last seven days:

```rs title="src/admin/resources/orders.rs" preview="A Placed rule with its comparisons open, from is after to isn’t in the range."
DateConstraint::new(Order::placed_at).label("Placed"),
```

If the column may be `null`, your team can also ask whether the date is filled or blank.

## Boolean constraint

A boolean constraint asks whether a column is true or false:

```rs title="src/admin/resources/products.rs" preview="A Home page rule set to is true, with Studio Headphones in the list behind it."
BooleanConstraint::new(Product::featured).label("Home page"),
```

## Select constraint

A select constraint offers the values and labels you pass to `options`. Your team may choose more than one, and a record matches if it has any of them:

```rs title="src/admin/resources/orders.rs" preview="A Status rule set to is Waiting for payment, with order 10265 in the list behind it."
SelectConstraint::new(Order::status).options([
    (OrderStatus::Pending, "Waiting for payment"),
    (OrderStatus::Processing, "Being packed"),
]),
```

If the column holds an [enum](../resources/enums.md), you may offer all of its values by passing `OrderStatus::options()`, as the first example does.

## Relationship constraint

A relationship constraint asks whether a record has any related records. Here, your team can find customers who have never ordered:

```rs title="src/admin/resources/customers.rs" preview="An Orders rule offering has any and has none, with has none chosen and Yuki Tanaka in the list behind it."
RelationshipConstraint::new(Customer::orders),
```

## Finding empty values

Text and date constraints notice when a column may be `null`. For a number or a select, add the `nullable` method to offer **is filled** and **is blank**:

```rs title="src/admin/resources/customers.rs" preview="A Region rule offering is, isn’t, is filled and is blank, with is blank chosen and Poppy Turner in the list."
SelectConstraint::new(Customer::region)
    .options([("CA", "California"), ("NY", "New York")])
    .nullable(),
```

A record without a value also matches **isn't** on a select, **doesn't equal**, and the opposite of every text comparison. A customer without a region is found by **Region isn't California**. To leave those customers out, your team adds a second rule, **Region is filled**.

The opposites that compare with a bound or a date, such as **is less than** and **isn't on**, leave out the records without a value. So does **is false**.

## Limiting the rules

By default, a query builder accepts 100 rules, with groups up to five levels deep. A long list of rules makes a slow query, so you may lower both limits using `max_rules` and `max_depth`:

```rs title="src/admin/resources/products.rs"
QueryBuilder::new()
    .constraints((
        NumberConstraint::new(Product::stock),
        BooleanConstraint::new(Product::featured),
    ))
    .max_rules(10)
    .max_depth(2),
```

Neither limit can be zero or higher than its default. With a depth of one, there are no "or" groups.

## Available methods

| Option | Method | Does |
|---|---|---|
| Fields | `constraints` | Choose what your team may write rules about. |
| Label | `label` | Name the query builder or a constraint. |
| URL name | `name` | Tell two query builders apart. |
| Limits | `max_rules`, `max_depth` | Lower the number of rules or of nested levels. |
| Text | `TextConstraint` | Compare part or all of a text. |
| Number | `NumberConstraint` | Compare with a number. |
| Date | `DateConstraint` | Compare with a day, a month, a year or a range such as the last seven days. |
| Boolean | `BooleanConstraint` | Ask whether a value is true. |
| Select | `SelectConstraint`, `options` | Compare with values from a list. |
| Relationship | `RelationshipConstraint` | Ask whether related records exist. |
| Comparisons | `operators` | Choose the comparisons for text, numbers or dates. |
| Empty values | `nullable` | Add **is filled** and **is blank** to a constraint. |

A query builder is a filter, so you may also keep it [in view](filters.md#keeping-a-filter-in-view).
