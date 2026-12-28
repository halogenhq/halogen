# Nested Resources

Give related records their own list, create and edit pages under the record that owns them.

## Introduction

A nested resource has its pages under a parent record. For example, the items of order 10263 are at `/admin/orders/10263/order-items`, and each item has its own Edit page.

A [relation manager](managing-relationships.md) also shows related records, but opens its forms over the parent's page. That works well for a short form. If the form is long, or your team needs to share a link to one item, use a nested resource. You may also use both, since a manager can show the [nested list](#list-the-records-in-a-relation-manager).

## Nesting a resource under its parent

Return the relationship that leads to the parent from the `parentRelationship` method. Halogen finds the parent's resource by its model:

```php title="app/Admin/OrderItemResource.php" preview="The items of one order with their product, quantity and price each."
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<OrderItem> */
class OrderItemResource extends Resource
{
    public function parentRelationship(Columns $item): Relation
    {
        return $item->order;
    }

    public function navigationLabel(): string
    {
        return 'Items';
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            Select::relationship($item->product->name)->label('Product')->searchable()->required(),
            TextInput::make($item->quantity)->required()->minValue(1),
            TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
        ]);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::relationship($item->product->name)->label('Product'),
            TextColumn::make($item->quantity)->numeric(0),
            TextColumn::make($item->unit_price)->label('Each')->money('USD'),
        ]);
    }
}
```

The list only has the items of that order. When your team creates an item, Halogen fills in the order, so the form needs no order field.

Register both resources in the panel. A nested resource doesn't appear in the sidebar, because its list only makes sense for one order. Link to it from the order's pages instead.

## Linking from the parent's pages

Add the nested resource to the order's [sub-navigation](record-pages.md) using `SubNavigationPage::resource`. The list then appears beside the order's View and Edit pages:

```php title="app/Admin/OrderResource.php"
use Halogen\Navigation\SubNavigationPage;

public function recordSubNavigation(): array
{
    return [
        SubNavigationPage::view(),
        SubNavigationPage::edit(),
        SubNavigationPage::resource(OrderItemResource::class),
    ];
}
```

### Showing a count

You may show the number of items beside the link using the `navigationBadge` method of the `HasNavigationBadge` interface. On a nested resource, `scopedQuery` holds the records of the parent that is open:

```php title="app/Admin/OrderItemResource.php"
use Halogen\Schema\NavigationBadge;

public function navigationBadge(): ?NavigationBadge
{
    $lines = $this->scopedQuery()->count();

    return $lines === 0 ? null : new NavigationBadge((string) $lines);
}
```

### Linking from elsewhere

The address of an item needs its order too. Pass the order as `parent`:

```php title="app/Admin/ItemLinks.php"
use App\Models\Order;

final class ItemLinks
{
    public function to(Order $order): string
    {
        return OrderItemResource::indexUrl(parent: $order);
    }
}
```

The other pages work [as on any resource](labels-and-urls.md#linking). `createUrl` takes `parent` too. `viewUrl` and `editUrl` find the order through the item. Your team can also find an item in the command palette if you [include nested records in search](global-search.md#include-nested-records).

## Showing the nested list on the parent's page

You may also show the items below the order's form, without writing a second form and table. Pass the nested resource to `ResourceRelationManager::make` in `relationManagers`:

```php title="app/Admin/OrderResource.php"
use Halogen\ResourceRelationManager;

public function relationManagers(): array
{
    return [
        ResourceRelationManager::make(OrderItemResource::class),
    ];
}
```

The manager uses the nested resource's table, buttons and policy. Its tab shows the resource's navigation label and icon. If the resource keeps a [trash](deleting-records.md), deleted items stay on the nested list, under its trash filter.

You may load it with the page or leave it out of one page, as with [any manager](managing-relationships.md#loading-a-table-with-the-page). Call these methods on the manager:

```php title="app/Admin/OrderResource.php"
use Halogen\Schema\Operation;

public function relationManagers(): array
{
    return [
        ResourceRelationManager::make(OrderItemResource::class)->eager()->hiddenOn(Operation::Edit),
    ];
}
```

## Understanding who can open a nested page

To open a nested page, a user must be able to reach the parent. If the parent isn't in its resource's scope, the response is `404`. If the user may not view it, the response is `403`.

The nested resource's own policy decides what the user can do with an item. An item opened under another order also returns `404`, so changing the number in the address doesn't reach it.

## What a nested resource can't do

A nested resource depends on one parent record, so some options don't apply:

- You can nest one level deep. A nested resource can't be the parent of another.
- It can't have [lenses](lenses.md) or a [cluster](../panels/navigation.md). It can't have [record pages](record-pages.md) of its own either.
- It can't be a [simple resource](listing-records.md#simple-resources), since its records have their own pages.
- It needs a slug that no other resource under the same parent uses. The slug can't be a word that a record's address already uses, such as `edit` or `create`.

If you break one of these rules, the panel's test fails. The error names the option to remove.

## Available methods

These methods place a resource under a parent and link to it.

| Option | Method | Does |
|---|---|---|
| Parent | `parentRelationship` | Nest the resource through the child's relationship. |
| Sub-navigation | `SubNavigationPage::resource` | Link to the list from the parent's pages. |
| Count | `navigationBadge` | Show a badge for this parent. |
| URL | `parent` | Name the parent when you link to a nested page. |
| Manager | `ResourceRelationManager` | Show the nested list on the parent's page. |
| Loading | `eager` | Send the manager's table with the page. |
| Visibility | `hiddenOn` | Leave the manager out of Edit or View. |
