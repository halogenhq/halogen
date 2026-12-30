# Grouping

Put records with the same value, day or related record together under a heading.

## Introduction

Grouping puts records with the same value together under a heading. You may offer your team one or more ways to group a [table](index.md) using `groups`. Pass the column to `Group::make`:

```php title="app/Admin/OrderResource.php" preview="Orders under the headings France, United Kingdom and United States, one order in each."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Group;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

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
            TextColumn::make($order->total)->money('USD'),
        ])->groups([Group::make($order->status), Group::make($order->shipping_country)]);
    }
}
```

Your team chooses a group under **Display**, in the **Group by** select. The table isn't grouped until they do.

The groups come in order, and your [sorting](sorting-and-pagination.md) then applies inside each one. If a group doesn't fit on one page, it continues on the next.

## Grouping by default

To open the table with a group already chosen, use `defaultGroup`:

```php title="app/Admin/OrderResource.php" preview="Orders grouped by country, with the Display panel open and Group by set to Shipping country, ascending."
use Halogen\Table\Group;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$byCountry = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::make($order->shipping_country)])->defaultGroup($order->shipping_country);
```

Pass the column of one of your groups. If it's none of them, the panel doesn't start.

Your team may still choose **Not grouped**. A link does the same with an empty group, as in `/admin/orders?group=`.

## Naming a group

By default, Halogen names a group after its column or its relationship. You may choose another name for the select using `label`:

```php title="app/Admin/OrderResource.php" preview="Orders grouped by country, with the Display panel open and Group by set to Destination."
use Halogen\Table\Group;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$byDestination = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::make($order->shipping_country)->label('Destination')]);
```

### Naming each group

By default, each heading shows the value from the database. You may write your own headings using `labels`:

```php title="app/Admin/OrderResource.php" preview="Orders under the headings Being packed, Waiting for payment and With the carrier."
use App\Enums\OrderStatus;

$byStatus = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([
    Group::make($order->status)->labels([
        OrderStatus::Processing->value => 'Being packed',
        OrderStatus::Pending->value => 'Waiting for payment',
        OrderStatus::Shipped->value => 'With the carrier',
    ]),
]);
```

If the column holds an [enum](../resources/enums.md), `Group::enum` names a heading after each case, as in `Group::enum($order->status)`. The groups follow the order of the cases.

The groups follow the order of your list. Any value that isn't on the list comes last, under its own name.

## Grouping by day

If you group by a date and time, almost every record gets its own group. To put a whole day together, use `Group::date`:

```php title="app/Admin/OrderResource.php" preview="Orders under the headings Saturday, November 21, Friday, November 20 and Saturday, November 14, 2026."
use Halogen\Table\Group;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$byDay = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::date($order->placed_at)->label('Day placed')->descending()]);
```

Days start and end in the user's time zone. In this example, `descending` puts the latest day first. Your team may reverse the order under **Display**.

## Grouping by a related record

You may group products by their category. Pass the category's name, as in `$product->category->name`, to `Group::relationship`:

```php title="app/Admin/ProductResource.php" preview="Products under the headings Headphones, Kitchen and Lighting."
use Halogen\Table\Group;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$byCategory = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->price)->money('USD'),
])->groups([Group::relationship($product->category->name)]);
```

Two categories with the same name stay apart, because Halogen groups by the record and not by its name. Products without a category come last.

## Folding a group

To let your team close the groups they don't need, use `collapsible`. Clicking a heading then hides its records:

```php title="app/Admin/OrderResource.php" preview="Orders grouped by country, with the United Kingdom group closed."
use Halogen\Table\Group;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$collapsible = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::make($order->shipping_country)->collapsible()]);
```

A long list may be easier to read with every group closed. To open the list on its headings alone, use `collapsed`. Your team then opens the groups they need:

```php title="app/Admin/OrderResource.php" preview="Orders grouped by country, with every group closed but the United Kingdom."
$collapsed = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->groups([Group::make($order->shipping_country)->collapsed()])->defaultGroup($order->shipping_country);
```

You don't need `collapsible` beside it.

## Adding totals to a group

If your columns have [summaries](summaries.md), each group shows its own. For example, you may see the units in stock for each category.

If only one column has a summary, it's in the group's heading. With more, an open group ends with a row of its own, and a closed one shows them all in its heading.

## Available methods

| Option | Method | Does |
|---|---|---|
| Choices | `groups` | Offer one or more groups. |
| Default | `defaultGroup` | Open the table with a group chosen. |
| Value | `Group::make` | Group by the value of a column. |
| Day | `Group::date` | Group a date and time by its day. |
| Related record | `Group::relationship` | Group by a related record. |
| Name | `label` | Change the group's name in the select. |
| Headings | `labels`, `Group::enum` | Write the headings and set their order. |
| Order | `descending` | Start from the highest value. |
| Folding | `collapsible`, `collapsed` | Let your team close a group, or start with every group closed. |
