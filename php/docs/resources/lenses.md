# Lenses

Give your team a second list of the same records, with its own URL, columns and query.

## Introduction

A lens is another list of the same records, with its own columns and query. For example, the Products list shows the whole catalog, while a **To restock** lens shows the active products that are running out, lowest stock first.

The policy is the same on both lists. If your team needs the same columns with one more condition, a [tab](../tables/tabs-and-saved-views.md) or a [filter](../tables/filters.md) on the main list may be enough.

## Adding a lens

Return the lenses from the `lenses` method of your resource. Each one needs a name and a table with at least one column. This one also has a query:

```php title="app/Admin/ProductResource.php" preview="The To restock list, with the products under ten units and the lowest stock first."
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Lens;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function lenses(Columns $product): array
    {
        return [
            Lens::make('low-stock')
                ->label('To restock')
                ->icon(Icon::PackageMinus)
                ->table(fn (): Table => Table::make([
                    TextColumn::make($product->name)->description($product->sku)->searchable(),
                    TextColumn::relationship($product->category->name)->label('Category'),
                    TextColumn::make($product->stock)->numeric(0)->sortable(),
                ])->defaultSort($product->stock))
                ->queryUsing(fn (Builder $query) => $query
                    ->where('status', ProductStatus::Active)
                    ->where('stock', '<', 10)),
        ];
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->stock)->required()->minValue(0),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
```

Links to the main list and its lenses appear beside the table, in the order you return them.

### Naming the lens

The name you pass to `Lens::make` is part of the address. This lens is at `/admin/products/lenses/low-stock`. Write the name in kebab case, and use each name once per resource. It can't be the name of a tab on the main list, or a word that a record's address already uses, such as `edit` or `create`. A nested resource can't have it as its slug either.

By default, the label comes from the name. You may set another using the `label` method, and add an icon using `icon`.

### Choosing the records

By default, a lens lists every record that the main list can. To keep only some of them, use the `queryUsing` method. The query you receive already follows the [resource's scope](../users/authorization.md), and your conditions add to it. If the list depends on who is reading it, call Laravel's `auth()->user()`.

Tabs, summaries, selected rows and [exports](exporting.md) on this page follow the query too.

### Building the table

The lens has its own `table`, which accepts the same columns, filters, tabs and groups as a resource's table. You can't make it `reorderable`, because it only shows some of the records in that order.

You may set the starting order using `defaultSort`. If you hide a column from some users with `visibleFor` on the main table, do it here too. The lens doesn't copy that rule.

The widgets of the main list don't appear on a lens.

## Opening a record from a lens

A product opens at its usual address, `/admin/products/{slug}`, with the resource's form. Once its stock reaches ten, or it isn't active, it leaves this lens but stays in the main list.

## Testing a lens

A good test has a record on each side of the limit:

```php title="tests/Feature/LowStockTest.php"
use App\Admin\ProductResource;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('lists the products to restock', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    [$low, $enough] = Product::query()->limit(2)->get()->all();
    $low->forceFill(['stock' => 9, 'status' => ProductStatus::Active])->save();
    $enough->forceFill(['stock' => 10, 'status' => ProductStatus::Active])->save();

    $this->panel()->resource(ProductResource::class)->lens('low-stock')->index()
        ->assertCanSeeTableRecords($low)
        ->assertCanNotSeeTableRecords($enough);
});
```

## Available methods

These methods define a lens and add it to its resource.

| Option | Method | Does |
|---|---|---|
| Registration | `lenses` | Add lenses to a resource in order. |
| Name | `Lens::make` | Create a lens and set the end of its URL. |
| Label | `label` | Change the text of the link and the heading. |
| Icon | `icon` | Add an icon to the link. |
| Table | `table` | Choose the columns, filters and order. |
| Query | `queryUsing` | Choose the records. |
