# Reordering

Let your team put records in order and save each one's position in a column.

## Introduction

Some lists have an order that only your team can decide, such as the categories in a store's menu. You may keep each category's position in an integer column and let your team move the rows. Pass the column to `reorderable`:

```php title="app/Admin/CategoryResource.php" preview="Three categories under a Reorder records button."
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([TextInput::make($category->name)->required()]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([TextColumn::make($category->name)])
            ->reorderable($category->position);
    }
}
```

The table gets a **Reorder records** button. It adds a handle to each row, which your team can drag or move with the keyboard. The menu of each row has **Move up** and **Move down**, for everyone who can't drag. Halogen saves the order after each move and numbers the positions from 1.

A record that your team creates, copies or imports comes last in the list. To give it another place, set the position in your `mutateBeforeCreate` [hook](../resources/lifecycle-hooks.md).

## Preparing the table

Moving one category changes the position of others, so the user needs to see the whole list. A reorderable table shows its records on [one page](sorting-and-pagination.md#showing-everything-on-one-page) and sorts them by the position. You may make it a [client-side table](custom-data.md#client-side) too.

The panel doesn't start if the table has another default sort, [groups](grouping.md) or [pages by cursor](sorting-and-pagination.md#keep-a-cursor-stable).

The button is disabled while the user searches, filters, opens a tab or sorts in another way.

A table that shows [cards](layout.md#showing-records-as-cards) or appears inside another page doesn't offer it. A phone shows cards too, so to reorder there, keep the rows using `withoutStackedOnMobile`.

One page holds up to 1,000 records. To allow a different number, change the table's [selection limit](sorting-and-pagination.md#limiting-bulk-selection).

## Choosing who may reorder

Since a move affects the whole list, the policy's answer can't depend on one record. Add a `reorder` method to the policy:

```php title="app/Policies/CategoryPolicy.php"
use App\Models\User;
use Illuminate\Auth\Access\Response;

public function reorder(User $user): Response
{
    return $this->keepsCatalog($user);
}
```

If the policy has no such method, the panel doesn't start. Users who fail the check see the list without the button.

A [read-only table](layout.md#making-a-table-read-only) doesn't offer reordering either.

## Counting down

By default, the first record has position 1. If the highest number should come first, sort the table in descending order:

```php title="app/Admin/CategoryResource.php"
use App\Models\Category;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

$category = new Columns(Category::class);

$countingDown = Table::make([TextColumn::make($category->name)])
    ->defaultSort($category->position, SortDirection::Descending)
    ->reorderable($category->position);
```

## Running code around a move

You may check an order before Halogen saves it using the `beforeReorder` hook. The `afterReorder` hook runs once the positions are saved. Both receive the records in the order the user chose:

```php title="app/Admin/CategoryResource.php"
use Halogen\Notification;

#[\Override]
public function beforeReorder(array $records): void
{
    abort_if($records !== [] && $records[0]->parent_id !== null, 403, "The store's menu opens with a top-level category.");
}

#[\Override]
public function afterReorder(array $records): void
{
    if ($records !== []) {
        Notification::make("{$records[0]->name} opens the store's menu")->send();
    }
}
```

The hooks and the save share one transaction. If a hook throws an exception, every record keeps its old position.

Halogen only writes the positions that changed, and it doesn't run your model's own hooks for them. The [activity log](../resources/activity-log.md) gets one entry, for the record that the user moved.

### Handling changes from someone else

If someone added a category after the page loaded, Halogen saves nothing and asks the user to reorder the updated list. If someone deleted one, nothing is saved either, and the move fails with a `404`.

## Testing the order

You may reorder the list in a test. Pass the key of every record to `reorder`, in the order you want:

```php title="tests/Feature/ReorderCategoriesTest.php"
use App\Admin\CategoryResource;
use App\Enums\Role;
use App\Models\Category;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('moves the second category up', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $categories = array_values(Category::query()->orderBy('position')->get()->all());
    $second = array_splice($categories, 1, 1)[0];

    $this->panel()->resource(CategoryResource::class)->reorder([$second, ...$categories])->assertSaved();

    expect($second->refresh()->position)->toBe(1);
});
```

## Using the order in your store

The position is an ordinary column. Sort by it wherever the store shows its categories. If your list counts down, sort in descending order here too:

```php title="app/Menu.php"
use App\Models\Category;
use Illuminate\Database\Eloquent\Collection;

final class Menu
{
    /** @return Collection<int, Category> */
    public function categories(): Collection
    {
        return Category::query()->orderBy('position')->get();
    }
}
```

## Available methods

The first two methods belong to the table. The hooks belong to the resource.

| Option | Method | Does |
|---|---|---|
| Position | `reorderable` | Save the order in an integer column. |
| Direction | `defaultSort` | Count up from the first record or down to the last. |
| Hooks | `beforeReorder`, `afterReorder` | Run code before or after the positions change. |
