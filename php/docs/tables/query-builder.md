# Query Builder

Let your team build a filter from rules they choose and combine.

## Introduction

A query builder is a [filter](filters.md) that your team puts together from rules. You decide which fields they may use by passing a list of constraints to the `constraints` method:

```php title="app/Admin/OrderResource.php" preview="The open Filters panel with two rules, Ships to starts with United and Status isn’t Cancelled, above the Add rule and Add “or” groups buttons."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\DateConstraint;
use Halogen\Table\QueryBuilder;
use Halogen\Table\SelectConstraint;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TextConstraint;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ])->filters([
            QueryBuilder::make()->label('Rules')->constraints([
                TextConstraint::make($order->shipping_country)->label('Ships to'),
                SelectConstraint::enum($order->status),
                DateConstraint::make($order->placed_at)->label('Placed'),
            ]),
        ]);
    }
}
```

Each rule has a field, a comparison and, when it needs one, a value. A record must match every rule to stay in the table.

To accept one thing or another, your team may press **Add “or” groups**. Each group holds its own rules, and a record needs to match only one of the groups.

The filter is called **Builder** unless you give it a `label`. A constraint may have a label too, as above. If a table has two query builders, give one another `name`, as you do for [two filters on one column](filters.md#using-a-column-twice).

If a rule in the URL isn't valid, the query builder doesn't filter the table at all, and a notice names it.

## Text constraint

A text constraint checks what a value contains, starts with, ends with or equals:

```php title="app/Admin/CustomerResource.php" preview="An Email rule with its comparisons open: contains, doesn’t contain, starts with, doesn’t start with, ends with, doesn’t end with and equals."
use Halogen\Table\TextConstraint;

TextConstraint::make($customer->email),
```

Every comparison comes with its opposite, such as **doesn't contain**, which also finds the records without a value. Capital letters and accents don't matter.

### Choosing the comparisons

If some comparisons don't help your team, you may list the ones to offer using `operators`. They appear in the order you give:

```php title="app/Admin/CustomerResource.php" preview="An Email rule offering ends with, doesn’t end with, equals and doesn’t equal."
use Halogen\Schema\QueryOperator;

TextConstraint::make($customer->email)->operators(QueryOperator::EndsWith, QueryOperator::Equals),
```

This works on text, number and date constraints. The panel won't start if a `QueryOperator` doesn't fit the constraint.

## Number constraint

A number constraint sets the lowest or highest value to accept, or asks for an exact one:

```php title="app/Admin/ProductResource.php" preview="A Stock rule with its comparisons open."
use Halogen\Table\NumberConstraint;

NumberConstraint::make($product->stock),
```

It takes any number column, decimals included.

## Date constraint

A date constraint finds records after or before a day, on that day, in a month or year, or in a range that moves with today, such as the last seven days:

```php title="app/Admin/OrderResource.php" preview="A Placed rule with its comparisons open, from is after to isn’t in the range."
use Halogen\Table\DateConstraint;

DateConstraint::make($order->placed_at)->label('Placed'),
```

## Boolean constraint

A boolean constraint asks whether a column is true or false:

```php title="app/Admin/ProductResource.php" preview="A Home page rule set to is true, with Studio Headphones in the list behind it."
use Halogen\Table\BooleanConstraint;

BooleanConstraint::make($product->featured)->label('Home page'),
```

## Select constraint

A select constraint offers the values and labels you pass to `options`. Your team may choose more than one, and a record matches if it has any of them:

```php title="app/Admin/OrderResource.php" preview="A Status rule set to is Waiting for payment, with order 10265 in the list behind it."
use Halogen\Table\SelectConstraint;

SelectConstraint::make($order->status)->options([
    'pending' => 'Waiting for payment',
    'processing' => 'Being packed',
]),
```

If the column holds an [enum](../resources/enums.md), you may offer all of its values using `SelectConstraint::enum`, as the first example does.

## Relationship constraint

A relationship constraint asks whether a record has any related records. Here, your team can find customers who have never ordered:

```php title="app/Admin/CustomerResource.php" preview="An Orders rule offering has any and has none, with has none chosen and Yuki Tanaka in the list behind it."
use Halogen\Table\RelationshipConstraint;

RelationshipConstraint::make($customer->orders),
```

## Finding empty values

If a column may be `null`, add the `nullable` method to its constraint to offer **is filled** and **is blank**:

```php title="app/Admin/CustomerResource.php" preview="A Region rule offering is, isn’t, is filled and is blank, with is blank chosen and Poppy Turner in the list."
use Halogen\Table\SelectConstraint;

SelectConstraint::make($customer->region)
    ->options(['CA' => 'California', 'NY' => 'New York'])
    ->nullable(),
```

A record without a value also matches **isn't** on a select, **doesn't equal**, and the opposite of every text comparison. A customer without a region is found by **Region isn't California**. To leave those customers out, your team adds a second rule, **Region is filled**.

The opposites that compare with a bound or a date, such as **is less than** and **isn't on**, leave out the records without a value. So does **is false**.

## Limiting the rules

By default, a query builder accepts 100 rules, with groups up to five levels deep. A long list of rules makes a slow query, so you may lower both limits using `maxRules` and `maxDepth`:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\BooleanConstraint;
use Halogen\Table\NumberConstraint;
use Halogen\Table\QueryBuilder;

QueryBuilder::make()
    ->constraints([
        NumberConstraint::make($product->stock),
        BooleanConstraint::make($product->featured),
    ])
    ->maxRules(10)
    ->maxDepth(2),
```

Neither limit can be zero or higher than its default. With a depth of one, there are no "or" groups.

## Available methods

| Option | Method | Does |
|---|---|---|
| Fields | `constraints` | Choose what your team may write rules about. |
| Label | `label` | Name the query builder or a constraint. |
| URL name | `name` | Tell two query builders apart. |
| Limits | `maxRules`, `maxDepth` | Lower the number of rules or of nested levels. |
| Text | `TextConstraint` | Compare part or all of a text. |
| Number | `NumberConstraint` | Compare with a number. |
| Date | `DateConstraint` | Compare with a day, a month, a year or a range such as the last seven days. |
| Boolean | `BooleanConstraint` | Ask whether a value is true. |
| Select | `SelectConstraint`, `options`, `SelectConstraint::enum` | Compare with values from a list. |
| Relationship | `RelationshipConstraint` | Ask whether related records exist. |
| Comparisons | `operators` | Choose the comparisons for text, numbers or dates. |
| Empty values | `nullable` | Add **is filled** and **is blank** to a constraint. |

A query builder is a filter, so you may also keep it [in view](filters.md#keeping-a-filter-in-view).
