# Custom Data Sources

Build a resource over files, an API or any other data that isn't a model in your application.

## Introduction

A resource usually reads a model from your database. But some records are elsewhere, such as product photos on a disk or customers in another system. You may write a record store for them, which tells Halogen how to list, find and change the records.

The resource then works like any other, with a list, pages, actions and a policy. If you only need a read-only table on a page, use a [table with custom data](../tables/custom-data.md).

This page builds a **Photos** list over the files that the product form uploads.

## Writing a record store

A store gives its records as instances of a model that has no table. The model names the key, and may cast its values:

```php title="app/Models/ProductPhoto.php"
use Illuminate\Database\Eloquent\Model;

/**
 * A photo in the `products/` folder of the public disk, which has no table.
 *
 * @property string $name
 * @property int $size In bytes.
 */
final class ProductPhoto extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'name';

    protected $keyType = 'string';
}
```

The store extends `RecordStore`. The interfaces that it implements say what else it can do.

This one lists the photos in the `products/` folder, finds one by its name and deletes it:

```php title="app/Stores/ProductPhotos.php"
use App\Models\ProductPhoto;
use Halogen\Eloquent\Columns;
use Halogen\Stores\DeletesRecords;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use SortDirection;

/**
 * @extends RecordStore<ProductPhoto>
 *
 * @implements FindsRecords<ProductPhoto>
 */
final class ProductPhotos extends RecordStore implements DeletesRecords, FindsRecords
{
    protected string $model = ProductPhoto::class;

    public function records(SourceQuery $query): SourcePage
    {
        $photos = (new Collection(Storage::disk('public')->files('products')))
            ->map(fn (string $path): ?ProductPhoto => $this->find(basename($path)))
            ->filter()
            ->filter(fn (ProductPhoto $photo): bool => $query->search === null || Str::contains($photo->name, $query->search, ignoreCase: true));

        // The last one is always the key.
        $order = [];
        foreach ($query->sort as $column => $direction) {
            $order[] = [$column, $direction === SortDirection::Descending ? 'desc' : 'asc'];
        }

        return new SourcePage(
            $photos->sortBy($order)->slice($query->offset(), $query->perPage),
            total: $photos->count(),
        );
    }

    public function sortable(Columns $photo): array
    {
        return [$photo->name, $photo->size];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function find(string $key): ?ProductPhoto
    {
        $path = "products/{$key}";
        if (Str::startsWith($key, '.') || Str::contains($key, ['/', '\\']) || Storage::disk('public')->missing($path)) {
            return null;
        }

        return (new ProductPhoto)->forceFill(['name' => $key, 'size' => Storage::disk('public')->size($path)]);
    }

    public function delete(string $key): void
    {
        abort_if($this->find($key) === null, 404);

        Storage::disk('public')->delete("products/{$key}");
    }
}
```

Laravel's container builds the store, so its constructor may ask for a client of another service.

### Choosing the key

Each record needs a key that never changes and that no other record has. Addresses and actions use it to name the record. The photos use their file name.

The key is the model's `$primaryKey`. If it's text, set `$keyType` and `$incrementing` too.

:::warning
The key comes from the address, so check it before you use it. This store refuses a name with a slash. Otherwise, a request could read or delete a file outside the folder.
:::

### Listing the records

`records` returns one page of rows. The query has the search text, the sort, the filters and the page that the user asked for. Your store has to apply them, in this order:

1. Keep the rows that match the search and the filters.
2. Sort them. The query's sort always ends with the key, so rows with equal values stay in the same order on every page.
3. Take the page, starting at `$query->offset()`.

A date filter asks for a range, such as the last seven days. Use `$query->period('taken_at')` to get its first and last moment in the panel's time zone. An end that the user left open is `null`.

Then tell Halogen what the store can do. List the columns it can sort in `sortable`, with the key among them, and those it can filter in `filterable`. Return `true` from `isSearchable` if it can search. If the table asks for more, the panel's test fails.

Return the total number of matches if you know it. Without a total, your team sees Previous and Next instead of page numbers.

In that case, return up to `$query->limit()` rows. The extra row tells Halogen that there's another page.

### Finding a record

`find`, of the `FindsRecords` interface, returns one record by its key. The View page, the Edit page and the actions on a row all need it. If there's no such record, or the user may not see it, return `null`. The response is then `404`.

### Deleting a record

`delete`, of the `DeletesRecords` interface, removes the record with this key. Without it, there are no **Delete** buttons.

:::warning
Halogen can't add a scope to your store. If a user or a [tenant](../users/tenancy.md) may only see some records, check that in every function that reads or writes.
:::

## Adding the resource

Write a policy for the model, as for any other. It receives the record that the store found:

```php title="app/Policies/ProductPhotoPolicy.php"
use App\Models\Product;
use App\Models\ProductPhoto;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class ProductPhotoPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, ProductPhoto $photo): bool
    {
        return true;
    }

    public function delete(User $user, ProductPhoto $photo): Response
    {
        if (! $user->isAdmin()) {
            return Response::deny('Only an admin deletes a photo.');
        }

        return Product::query()->whereJsonContains('images', "products/{$photo->name}")->exists()
            ? Response::deny('A product shows this photo: remove it from the product first.')
            : Response::allow();
    }
}
```

Then name the store in the resource's `$recordStore`, beside the model, and [register the resource](index.md#registering-the-resource) on the panel:

```php title="app/Admin/PhotoResource.php" preview="The Photos list with file names and sizes in bytes, the largest first."
use App\Models\ProductPhoto;
use App\Stores\ProductPhotos;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<ProductPhoto> */
#[Navigation(icon: Icon::Images)]
#[Slug('photos')]
final class PhotoResource extends Resource
{
    protected string $model = ProductPhoto::class;

    protected ?string $recordStore = ProductPhotos::class;

    public function modelLabel(): string
    {
        return 'photo';
    }

    public function pluralModelLabel(): string
    {
        return 'photos';
    }

    public function navigationLabel(): string
    {
        return 'Photos';
    }

    public function recordTitle(Columns $photo): Column
    {
        return $photo->name;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function hasViewPage(): bool
    {
        return false;
    }

    // The product's form changes the photos.
    public function form(Columns $photo): Form
    {
        return Form::make([]);
    }

    public function table(Columns $photo): Table
    {
        return Table::make([
            TextColumn::make($photo->name)->label('File name')->sortable()->searchable(),
            TextColumn::make($photo->size)->numeric(0)->suffix(' bytes')->sortable(),
        ])->defaultSort($photo->size, SortDirection::Descending)->paginated([25, 50]);
    }
}
```

Your team adds photos on the product form, so this resource only needs a list. Return `false` from `hasCreatePage`, `hasEditPage` and `hasViewPage` to leave them out.

By default, each row has a menu with **Edit** and **Delete**, and selected rows have **Delete**. Halogen leaves out what your store or your pages don't support, so this menu only has **Delete**.

If you keep a page, the store must support it. Create and Edit need a form too. The panel's test checks this.

The [navigation](index.md), [lifecycle hooks](lifecycle-hooks.md), [table widgets](../widgets/dashboards.md#table-widgets) and notifications work as they do for a model. Only a widget's `queryUsing` doesn't, because it changes a model's query. You may also open the resource to [AI clients](../ai-and-api/resource-access.md) and to the [HTTP API](../ai-and-api/http-api.md). They read and write through your store too.

## Creating and updating records

If the data can change, the store may write it too. This store keeps the notices of a website in a table that belongs to another application:

```php title="app/Stores/Notices.php"
use App\Models\Notice;
use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\CreatesRecords;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Stores\StaleSave;
use Halogen\Stores\UpdatesRecords;
use Halogen\Stores\VersionsRecords;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;
use SortDirection;
use stdClass;

/**
 * @extends RecordStore<Notice>
 *
 * @implements CreatesRecords<Notice>
 * @implements FindsRecords<Notice>
 * @implements UpdatesRecords<Notice>
 * @implements VersionsRecords<Notice>
 */
final class Notices extends RecordStore implements ChecksExistence, CreatesRecords, FindsRecords, UpdatesRecords, VersionsRecords
{
    protected string $model = Notice::class;

    public function records(SourceQuery $query): SourcePage
    {
        $rows = $this->notices()
            ->orderBy('key', $query->sort['key'] === SortDirection::Descending ? 'desc' : 'asc')
            ->offset($query->offset())
            ->limit($query->limit())
            ->get();

        return new SourcePage($rows->map($this->notice(...)));
    }

    public function sortable(Columns $notice): array
    {
        return [$notice->key];
    }

    public function find(string $key): ?Notice
    {
        $row = $this->notices()->where('key', $key)->first();

        return $row === null ? null : $this->notice($row);
    }

    public function create(Model $notice): Notice
    {
        $notice->key = (string) Str::ulid();
        $notice->revision = 1;
        $this->notices()->insert($notice->only('key', 'body', 'revision'));

        return $notice;
    }

    public function version(Model $notice): string
    {
        return (string) $notice->revision;
    }

    public function update(string $key, Model $notice, ?string $version): Notice
    {
        // Revisions start at 1, so a version that isn't one matches none.
        $revision = ctype_digit($version ?? '') ? (int) $version : 0;
        $written = $this->notices()
            ->where('key', $key)
            ->where('revision', $revision)
            ->update(['body' => $notice->body, 'revision' => $revision + 1]);
        $current = $this->find($key) ?? abort(404);

        return $written === 0 ? throw new StaleSave($current) : $current;
    }

    public function exists(string $key): bool
    {
        return $this->notices()->where('key', $key)->exists();
    }

    private function notices(): Builder
    {
        return DB::table('storefront_notices');
    }

    private function notice(stdClass $row): Notice
    {
        return (new Notice)->forceFill(['key' => $row->key, 'body' => $row->body, 'revision' => $row->revision]);
    }
}
```

The interfaces are `FindsRecords`, `CreatesRecords`, `UpdatesRecords`, `DeletesRecords`, `VersionsRecords` and `ChecksExistence`. Each has one method.

The functions that create and update receive a model that holds the form's validated values. They return the record as it is after the write.

In `update`, `getOriginal` tells you what the record held before the form changed it. To refuse a value, throw a `ValidationException`. Its message appears under the field.

### Refusing a stale save

Two people may edit the same notice at once. Without a check, the second save would replace the first one, and nobody would notice.

If your records have a revision or a modification time, return it from `version`. The Edit page sends it back with the save. Compare it in the same step as the write, as the example does with a condition on the update.

If it doesn't match, or it isn't a version that your store could have given, write nothing and throw a `StaleSave` with the current record. Your team then sees [what changed](editing-records.md#stale-saves).

If the store has no version, Halogen compares the form's values before it calls your function. That catches most cases, but not a change made during the call. To turn the check off, return `false` from `hasVersionCheck` on the resource. The last save then wins.

### Handling a failed write

A store writes outside the panel's database transaction. This changes two things:

- An error in a hook that runs after the write doesn't undo it. Check what you need in a hook that runs before it.
- A bulk action writes each record on its own. If one fails, the others stay written.

For the same reason, an action on a store can't be `atomic`. An `undoable` action needs a store that can update, so that Halogen can put the values back.

### Telling a deleted record from a private one

If the panel has an [activity log](activity-log.md), add `exists`. It says whether the key exists, whoever may see it. The log can then show the entries of a deleted record. Without it, the log leaves out every entry whose record the reader can't find.

## Testing the store

Halogen has a test that checks a store against these rules. Give it a few keys that exist and tell it what a search should find:

```php title="tests/Feature/ProductPhotosTest.php"
use App\Enums\Role;
use App\Models\User;
use App\Stores\ProductPhotos;
use Halogen\Testing\StoreFixtures;
use Illuminate\Support\Facades\Storage;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('keeps the photos as a record store does', function () {
    Storage::fake('public');
    Storage::disk('public')->put('products/aria-front.jpg', 'the front');
    Storage::disk('public')->put('products/aria-side.jpg', 'the right');
    Storage::disk('public')->put('products/nova-front.jpg', 'the speaker');
    Storage::disk('public')->put('logo.svg', "the shop's logo");
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());

    TestCase::assertStoreConforms(new ProductPhotos, new StoreFixtures(
        ['aria-front.jpg', 'aria-side.jpg', 'nova-front.jpg'],
        search: ['aria', ['aria-front.jpg', 'aria-side.jpg']],
        sort: 'size',
        outside: '../logo.svg',
    ));
});
```

It checks that every key can be found and that each page has the right rows in a steady order. You may tell it more about your store:

- `search` takes a text and the keys it should find.
- `sort` takes a column in which at least two records have the same value.
- `outside` names a key that the store must refuse.
- `create` and `update` take the values to save, if the store writes.

:::warning
If the store can delete, the test deletes a record. It takes the one it wrote, or the first key you gave when it wrote none. Only run it on test data.
:::

## What a custom source can't do

These features read or write a model's table, so a resource over a store doesn't have them:

- a query scope, a tenant's ownership and a version column, which the store handles itself
- [lenses](lenses.md), [soft deletes](deleting-records.md) and reordering
- [relation managers](managing-relationships.md) and [nesting under a parent](nested-resources.md)
- [global search](global-search.md)
- [imports](importing.md) and [exports](exporting.md)
- tabs, groups and cursor pagination in the table
- a plugin's field that keeps its value outside the record

A column or a field can't name a relation of the model, and `unique` isn't allowed. Check a unique value in `create` and `update` instead. A repeater over a list in the record itself works.

The records can't have [discussions or shared rich text](../panels/collaboration.md).

## Available methods

These functions make up a record store and connect it to a resource.

| Option | Method | Does |
|---|---|---|
| List | `RecordStore::records` | Return one page of rows. |
| List options | `sortable`, `isSearchable`, `filterable` | Say what the list can sort, search and filter. |
| Date filter | `SourceQuery::period` | Read the range that a date filter asks for. |
| Key | The model's `$primaryKey` | Name the field that identifies a record. |
| Find | `FindsRecords::find` | Return a record by its key. |
| Create | `CreatesRecords::create` | Add a record. |
| Update | `UpdatesRecords::update`, `StaleSave` | Write a record or report a stale save. |
| Delete | `DeletesRecords::delete` | Remove a record. |
| Version | `VersionsRecords::version` | Return a record's revision. |
| Existence | `ChecksExistence::exists` | Say whether a key exists for anyone. |
| Supported writes | The store's interfaces | Say which functions the store has. |
| Resource | `$recordStore` | Build a resource over the store. |
| Pages | `hasCreatePage`, `hasEditPage`, `hasViewPage` | Leave out a page. |
| Stale saves | `hasVersionCheck` | Save without comparing versions. |
| Clients | `ai`, `api` | Open the resource to AI clients and scripts. |
| Test | `assertStoreConforms`, `StoreFixtures` | Check the store against these rules. |
