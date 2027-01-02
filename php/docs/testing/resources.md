# Testing Resources

Test the lists, forms, permissions, exports, pages and widgets of your panel as each role.

## Introduction

To test a resource, open one of its pages as a user and check what the page shows. After a save, check the database too. This page starts with the list and the form, then covers permissions, exports, pages and widgets.

This test searches the orders for a number, then opens the Edit page of the order that it finds:

```php title="tests/Feature/FindAnOrderTest.php"
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('finds an order by its number', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    [$order, $other] = Order::query()->where('status', OrderStatus::Pending)->limit(2)->get();
    $orders = $this->panel()->resource(OrderResource::class);

    $orders->search($order->number)
        ->index()
        ->assertCountTableRecords(1)
        ->assertCanSeeTableRecords($order)
        ->assertCanNotSeeTableRecords($other);

    $orders->edit($order)
        ->assertProp('record.status', 'pending')
        ->assertFormFieldExists('number');
});
```

 The second order proves that the search leaves something out.

Call `resource` on the panel, then open a page with `index`, `create`, `show` or `edit`. Each returns the page with its assertions.

Name a record by its model or its key. Name a column or a field by its name, or with `Columns` as in your resource. Check any other value of the page with `assertProp` and `assertMissingProp`, or read it with `prop`.

## Testing the list

### Searching, sorting and filtering

You may combine a search, a sort and filters in one request. Check the order of the rows as well:

```php title="tests/Feature/FilterProductsTest.php"
use App\Admin\ProductResource;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('finds the active headphones', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $aria = Product::query()->where('sku', 'AUD-1001')->firstOrFail();
    $studio = Product::query()->where('sku', 'AUD-1003')->firstOrFail();
    $skillet = Product::query()->where('sku', 'KIT-2001')->firstOrFail();

    $this->panel()->resource(ProductResource::class)
        ->search('headphones')
        ->sort('name', SortDirection::Descending)
        ->filter('status', ProductStatus::Active)
        ->index()
        ->assertTableFilterExists('status')
        ->assertCountTableRecords(2)
        ->assertCanSeeTableRecords($studio, $aria)
        ->assertCanNotSeeTableRecords($skillet)
        ->assertProp('records.data.0.name', $studio->name);
});
```

The count covers every record that matches, on all pages. If the list has a [count limit](../tables/sorting-and-pagination.md#limiting-the-count), the number isn't exact above that limit. If the list [skips the count](../tables/sorting-and-pagination.md#skipping-the-count), you get the number of rows on this page.

To sort equal rows by a second column, call `sort` again. To add anything else to the address, use `query`, as in `query('page', 2)`. You may check one value of a row with `assertTableColumnState`, which takes the column, the value and the record.

The address also takes `tab`, `group`, `page` and `per_page`. To search in one column, add `search_columns[email]`. The labels above a filtered list are in `filterIndicators`.

Some lists [load their rows after the page](../production/performance.md). The `index` method loads these rows for you.

### Testing tabs and saved views

This test opens the **Pending** tab. The tab must list a pending order and leave out a shipped one:

```php title="tests/Feature/PendingTabTest.php"
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('holds the pending orders in the Pending tab', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $pending = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $shipped = Order::query()->where('status', OrderStatus::Shipped)->firstOrFail();
    $tab = $this->panel()->resource(OrderResource::class)->tab('pending');

    $tab->search($pending->number)->index()->assertCanSeeTableRecords($pending);
    $tab->search($shipped->number)->index()->assertCanNotSeeTableRecords($shipped);
});
```

You may also test each step of a [saved view](../tables/tabs-and-saved-views.md):

- Save it with `saveView`, which takes a name, a `layout`, `isShared` and `isDefault`.
- Read it with `savedView`, or read them all with `savedViews`.
- Change it with `updateView`, and delete it with `deleteView`.
- Check that another user can't see it with `assertSavedViewMissing`.

For a [lens](../resources/lenses.md), call `lens` with its name before `index`.

### Testing the global search

The page about [global search](../resources/global-search.md#testing-global-search) has a test that finds a record. Send a search with `globalSearch`, which returns the groups that the user finds. Then check the results:

- Each group has a `label` and its `results`.
- Each result has a `title`, a `url` and its `details`.
- If the user finds nothing, `globalSearch` returns an empty array.

### Testing an editable column

A cell saves without the form, so test who may change it. In Shop, staff can't feature a product:

```php title="tests/Feature/FeatureAProductTest.php"
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Halogen\Eloquent\Columns;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it("doesn't let the staff feature a product", function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $product = Product::query()->firstOrFail();

    $this->panel()->resource(ProductResource::class)
        ->updateColumn((new Columns(Product::class))->featured, true, $product)
        ->assertForbidden();
});
```

If the list sends the version of each record, pass it on as the last argument. Without one, the kit writes over any version. To test [reordering](../tables/reordering.md), call `reorder` with the keys in their new order. For a [tree](../tables/tree.md#testing-a-move), call `move` with the record's new parent.

### Testing rows from another source

If your table reads its rows from [another source](../tables/custom-data.md), that source sorts them. Rows with equal values must always come in the same order, or a row may show up on two pages:

```php title="tests/Feature/ShippingRatesTest.php"
use App\Admin\CarrierRates;
use Halogen\Table\SourceQuery;
use Illuminate\Support\Facades\Http;

it('keeps rates with one price in one order', function () {
    Http::fake(['api.carrier.example/rates' => Http::response([
        ['service' => 'Ground', 'price' => '9.00', 'days' => 5],
        ['service' => 'Economy', 'price' => '9.00', 'days' => 8],
        ['service' => 'Freight', 'price' => '9.00', 'days' => 6],
    ])]);
    $services = fn (int $page) => collect([...(new CarrierRates)->records(new SourceQuery(
        search: null,
        searched: [],
        sort: ['price' => SortDirection::Descending, 'service' => SortDirection::Ascending],
        filters: [],
        page: $page,
        perPage: 2,
    ))->rows])->pluck('service')->all();

    expect([...$services(1), ...$services(2)])->toBe(['Economy', 'Freight', 'Ground']);
});
```

## Testing a form

### Creating, editing and deleting

Read the record again after each save. Start an edit from `submitted`, which holds everything that the open form would send, and check the save with `assertSaved`. It leaves out the version of the record, so [pass it](#testing-a-stale-save) if the save must notice other changes. Shop's test adds, renames and deletes a customer:

```php title="tests/Feature/CustomerLifeTest.php"
use App\Admin\CustomerResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Halogen\Action\DeleteAction;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertModelMissing;

it('adds, renames and deletes a customer', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $customers = $this->panel()->resource(CustomerResource::class);

    $customers->store(['name' => 'Mai Pham', 'email' => 'mai@example.com', 'country' => 'Vietnam', 'discount' => 0])->assertSaved();
    $mai = Customer::query()->where('email', 'mai@example.com')->firstOrFail();

    $opened = $customers->edit($mai)->submitted();
    $customers->update($mai, [...$opened, 'name' => 'Mai Pham Thi'])->assertSaved();
    expect($mai->refresh()->name)->toBe('Mai Pham Thi');

    $customers->callAction(DeleteAction::class, $mai)->assertSaved();
    assertModelMissing($mai);
});
```

You may want to test a few other saves:

- To save and create another record, send a `POST` to the resource's address with `?_another=1`.
- To save one section of the form, send a `PATCH` to the record's address with `?_section=1`.
- To click a [button of the form](../resources/drafts-and-publishing.md), send it with `?_button=` and the name of the button.
- For a form that saves itself, use `autosave`. This save shows no message.

Some resources have [no pages of their own](../resources/listing-records.md), and open their forms over the list. The `edit` and `create` methods open these forms too, and their values are in `recordModal`:

```php title="tests/Feature/RenameACategoryTest.php"
use App\Admin\CategoryResource;
use App\Enums\Role;
use App\Models\Category;
use App\Models\User;
use Halogen\Schema\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('renames a category in the list', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $category = Category::query()->firstOrFail();
    $categories = $this->panel()->resource(CategoryResource::class);

    $categories->edit($category)->assertProp('recordModal.record.name', $category->name);

    $categories->update($category, ['name' => 'Studio sound', 'slug' => 'studio-sound'])
        ->assertNotified(Status::Success, 'Category saved');
    expect($category->refresh()->slug)->toBe('studio-sound');
});
```

### Testing validation

If a request asks for JSON, wrong values answer `422`. The form in the browser works differently: it goes back to its page and shows a message on each field. Your test sends the form as the browser does, so open the page again to see the message:

```php title="tests/Feature/CustomerValidationTest.php"
use App\Admin\CustomerResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('requires an email address', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customers = $this->panel()->resource(CustomerResource::class);

    $customers->store(['name' => 'Mai Pham', 'country' => 'Vietnam', 'email' => ''])
        ->assertInvalid('email')
        ->assertNotNotified();
    $customers->create()->assertInvalid('email');
});
```

If the save must succeed, use `assertSaved`. It fails if a field is wrong or if the panel refuses the save.

To check the values without saving them, call `validate`. To check only some fields, name them in `only`.

### Testing the fields

You may check that a form has a field, and check its rules with `validate`:

```php title="tests/Feature/ProductFieldsTest.php"
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('asks for a short SKU', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $products = $this->panel()->resource(ProductResource::class);

    $products->create()
        ->assertFormFieldExists('sku')
        ->assertFormFieldExists('category_id')
        ->assertFormFieldVisible('featured');
    $products->validate(['sku' => ''], only: ['sku'])->assertInvalid('sku');
    $products->validate(['sku' => str_repeat('A', 33)], only: ['sku'])->assertInvalid('sku');
});
```

Each state of a field has its own check:

- **Missing:** the browser never receives the field. Use `assertFormFieldDoesNotExist` to check that a role can't read it.
- **Hidden:** the browser receives the field but doesn't show it. Use `assertFormFieldHidden`, or `assertFormFieldVisible` for a field that shows.
- **Disabled:** the field shows, but the form doesn't send it. Use `assertFormFieldDisabled` or `assertFormFieldEnabled`.
- **Read-only:** the user can't change the field. Use `assertFormFieldReadOnly`.

### Testing a field that changes others

This test chooses a customer, and checks that the form fills in the country:

```php title="tests/Feature/OrderFormTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\Order;
use App\Models\User;
use Halogen\Eloquent\Columns;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('fills the country from the customer', function () {
    /** @var TestCase $this */
    $customer = Customer::query()->firstOrFail();
    $order = new Columns(Order::class);
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    $this->panel()->resource(OrderResource::class)
        ->formState($order->customer_id, ['customer_id' => $customer->id])
        ->assertOk()
        ->assertJsonPath('state.shipping_country', $customer->country);
});
```

The `formState` method answers with JSON, and the changed fields are in `state`. Check that a field stays as it was with `assertJsonMissingPath`.

To test the Edit form, pass the record as the last argument. 

### Testing the choices of a select

Search a [relationship select](../forms/relationship-select.md) as the user who sees it. This test finds a customer by name:

```php title="tests/Feature/CustomerSelectTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('finds a customer by name', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customer = Customer::query()->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->options('customer_id', search: $customer->name)
        ->assertOk()
        ->assertExactJson([['value' => (string) $customer->id, 'label' => $customer->name]]);
});
```

You may add these to the address, as in `/admin/orders/fields/customer_id/options?search=Mai`:

- `values[]` reads the labels of records that are already chosen.
- `parent` sends the value of the field that the choices depend on. If that field holds several values, repeat `parent[]` for each.
- `record` names the record that you edit.

Selects in other places have their own addresses:

- The choices of a filter are at `{resource}/filters/{filter}/options`. For a select in a [filter's form](../tables/filters.md#schema), use `{resource}/filters/{filter}/fields/{field}/options`.
- The choices in an action's form are at the action's address, followed by `/fields/{field}/options`.

If the select can create a record, its form is at `{resource}/fields/{field}/option-form`. To edit a choice, add its key. After the save, check `option.value` and `option.label` in the flash.

### Testing an upload

An upload answers with a token, and the form then sends this token in place of the file. Fake two disks, the one for waiting files and the one that keeps them:

```php title="tests/Feature/ProductPhotoTest.php"
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Storage;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\post;

it('adds a photo to a product', function () {
    /** @var TestCase $this */
    Storage::fake('local');
    Storage::fake('public');
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $product = Product::query()->where('sku', 'KIT-2003')->firstOrFail();

    $token = post(
        "/admin/uploads?resource=products&field=images&record={$product->slug}",
        ['file' => UploadedFile::fake()->image('apron.png', 800, 800)],
        ['Accept' => 'application/json'],
    )->assertOk()->json('token');

    $this->panel()->resource(ProductResource::class)
        ->update($product, ['name' => $product->name, 'images' => [$token]])
        ->assertSaved();

    $images = $product->refresh()->images ?? [];
    expect($images)->toHaveCount(1);
    Storage::disk('public')->assertExists($images);
});
```

Check that the file is on its disk, as this test does. The token alone doesn't prove that the file was kept.

### Testing a stale save

Two people may edit the same order at once. To test this, keep `record.$version` from the first page, change the order, then save with that version as the last argument:

```php title="tests/Feature/StaleOrderTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('keeps the other address when a save is stale', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $orders = $this->panel()->resource(OrderResource::class);
    $page = $orders->edit($order);
    $opened = $page->submitted();
    $version = $page->prop('record.$version');

    $orders->update($order, [...$opened, 'shipping_country' => 'Norway'], $version)->assertSaved();
    $orders->update($order, [...$opened, 'shipping_country' => 'Thailand'], $version)
        ->assertInertiaFlash('conflict.theirs.shipping_country', 'Norway');

    expect($order->refresh()->shipping_country)->toBe('Norway');
});
```

The save must write nothing. The values that the other person saved are in `conflict.theirs`. Without a version, the kit saves over any version, as `If-Match: *` does.

### Filling the form from a link

A link may open the Create page with some values already filled in. Check the customer that the form starts with:

```php title="tests/Feature/NewOrderTest.php"
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('starts an order with the customer of the link', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customer = Customer::query()->firstOrFail();

    $this->panel()->get("orders/create?fill[customer_id]={$customer->id}")
        ->assertProp('optionLabels.customer_id', $customer->name);
});
```

## Testing the View page

Check the values that the page shows, and the buttons in its header:

```php title="tests/Feature/ViewAnOrderTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Action\EditAction;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('shows the order', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->show($order)
        ->assertProp('record.number', $order->number)
        ->assertHeaderActionVisible(EditAction::class);
});
```

If only some roles may see a value, open the page as a role that may not. Check that the value is gone with `assertMissingProp`, as in `assertMissingProp('record.total')`.

## Testing related records

A [relation manager](../resources/managing-relationships.md) shows the related records under a record. This test adds a product to an order, then reads the order's lines:

```php title="tests/Feature/OrderLinesTest.php"
use App\Admin\OrderResource;
use App\Admin\RelationManagers\OrderItems;
use App\Enums\Role;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('adds a product to an order', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();
    $product = Product::query()->firstOrFail();
    $items = $this->panel()->resource(OrderResource::class)->relationManager(OrderItems::class, $order);
    $count = $order->items()->count();

    $items->store(['product_id' => $product->id, 'quantity' => 2, 'unit_price' => $product->price])->assertSaved();

    $items->table()->assertCountTableRecords($count + 1);
});
```

The same helper tests the rest of the table:

- Search the lines with `search`, `sort`, `filter` and `query`.
- Open and save a line with `edit` and `update`.
- Run an action with `callAction` or `callBulkAction`.
- Link records with `associate` or `attach`, which also takes the values of the link.
- Find the records that a user may link with `linkable`.

Read the table on the Edit page with `table`, and on the View page with `viewTable`. If a field changes others, use `formState`.

For a [nested resource](../resources/nested-resources.md), call `under` with the parent record. Then try a record of another parent, which must answer `404`.

## Testing permissions

First check what the page offers, then send the request that it doesn't offer. The second half matters most, because a hidden button protects nothing by itself:

```php title="tests/Feature/CatalogPermissionsTest.php"
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\Status;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('lets the staff read the catalog without changing it', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $product = Product::query()->where('sku', 'KIT-2001')->firstOrFail();
    $products = $this->panel()->resource(ProductResource::class);

    $products->search('Skillet')->index()
        ->assertProp('canCreate', false)
        ->assertCanSeeTableRecords($product)
        ->assertRecordForbidden(RecordAbility::Update, $product);
    $products->edit($product)->assertForbidden();

    $products->update($product, ['name' => 'Renamed'])
        ->assertNotified(Status::Danger, 'Only an admin changes the catalog.');
    expect($product->refresh()->name)->toBe('Cast Iron Skillet');
});
```

To check a single row, use `assertRecordAllowed` and `assertRecordForbidden` with an ability, such as `RecordAbility::Delete`.

### Comparing what each role sees

You may keep the fields, columns and actions that a role sees in a file. If they change, the test fails, so nobody shows a field to a role by mistake:

```php title="tests/Feature/OrderSchemaTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('shows each role its fields, columns and actions', function (Role $role) {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', $role)->firstOrFail());

    $this->panel()->resource(OrderResource::class)->assertSchemaSnapshot($role->value);
})->with([Role::Admin, Role::Staff]);
```

The first run writes the file in `tests/snapshots` and passes. Commit it with the test, because a missing file fails wherever `CI` is set. After a change, the test writes the file again and fails once. Read the difference before you commit it.

The file describes the form and the table, but holds no records. It leaves out the choices of a relationship filter. Dates, secrets and defaults that depend on the user are replaced with a placeholder. To test the values themselves, send a request.

## Testing exports and imports

### Testing an export

Read the rows of the file and check them. You may name the columns and the records that the user picks:

```php title="tests/Feature/ExportOrdersTest.php"
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('exports the pending orders alone', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    $pending = Order::query()->where('status', OrderStatus::Pending)->get()->map(fn (Order $order): string => "#{$order->number}");

    $rows = $this->panel()->resource(OrderResource::class)->tab('pending')->exportRows(columns: ['number']);

    expect($rows[0])->toBe(['Number'])
        ->and(array_column(array_slice($rows, 1), 0))->toEqualCanonicalizing($pending->all());
});
```

The search, the filters and the tab of the list apply to the export too. Pass the selected records as `records`. If the user picks every row but a few, pass those few as `except`. If the dialog asks for options, pass the answers as `options`. To test the download itself, use `export`, which also takes a `format`.

### Testing an export in the queue

A large export runs [in the queue](../production/queues-and-files.md). By default, your tests use Laravel's `sync` connection, which runs every job before the request ends. Call `Notification::fake()` and start the export. Then check that the user hears about the file with `assertDatabaseNotificationSent($user, 'Export ready')`.

### Testing a format of your own

If a plugin of yours exports to [a file format of its own](../resources/exporting.md#writing-your-own-format), you may use a fake format in your tests. Create it with an ID and a file extension, as in `FakeExportFormat::make('json-lines', 'jsonl')`. Then add it to the formats of the export.

After an export, check the columns and the number of rows with `assertWrote`. If the export must write no file, use `assertNothingWritten`.

### Testing an import

Import a small file with a row that must be refused. Then check the records, and the message that the user finds under the bell:





```php title="tests/Feature/ImportCustomersTest.php"
use App\Admin\CustomerResource;
use App\Models\Customer;

it('imports a sign-up sheet and refuses a wrong address', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    actingAs($staff);
    $sheet = <<<'CSV'
        Full name,Email,Country
        Mai Pham,mai@example.com,Vietnam
        Sam Rivera,not an address,Canada
        CSV;

    $this->panel()->resource(CustomerResource::class)->import($sheet, mapping: ['name' => 'Full name', 'email' => 'Email', 'country' => 'Country']);

    expect(Customer::query()->where('email', 'mai@example.com')->sole()->country)->toBe('Vietnam')
        ->and(Customer::query()->where('name', 'Sam Rivera')->exists())->toBeFalse()
        ->and($staff->notifications()->sole()->data['body'])->toBe('1 row imported. 1 row failed.');
});
```

The `mapping` names the file's header for each column of the import. Leave it out if the import finds the headers by itself. If the dialog asks for options, pass the answers as `options`.

## Testing pages and widgets

### Testing the dashboard

Widgets load their numbers after the page. This test loads them, and checks how many orders have each status:

```php title="tests/Feature/DashboardTest.php"
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('counts the orders of the month by their status', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    Order::query()->update(['status' => OrderStatus::Shipped, 'placed_at' => now()->subWeek()]);

    $this->panel()->get()
        ->assertProp('dashboard.url', '/admin')
        ->assertWidgetVisible(ShopOverview::class)
        ->assertWidgetVisible(RevenuePerWeek::class);

    $statuses = $this->panel()->widgetData(OrdersByStatus::class);
    expect($statuses['labels'])->toBe(['Pending', 'Processing', 'Shipped', 'Delivered', 'Cancelled'])
        ->and(data_get($statuses, 'datasets.0.data'))->toBe([0, 0, Order::query()->count(), 0, 0]);
});
```

The `widgetData` method returns what the browser receives, and fails the test if the widget fails. If the widget is on another page, pass the path of that page, such as `reports`.

If a role may not see a widget, check this with `assertWidgetHidden`. If the dashboard has filters, their values are in `filters`, and the labels of the chosen records are in `optionLabels`. Wrong values are in `filterErrors`.

### Testing a page with a form

This test sends the settings page without a name, and finds the message on the field:

```php title="tests/Feature/SettingsPageTest.php"
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;

it('requires a name for the store', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $this->panel()->get('settings')->assertFormFieldExists('store_name');

    from('/admin/settings')
        ->patch('/admin/settings', ['store_name' => '', 'support_email' => 'help@example.com'])
        ->assertRedirect('/admin/settings');
    $this->panel()->get('settings')->assertInvalid('store_name');
});
```

You may also check these values of the page:

- `page.submit` is true if the page has a form to save.
- `page.submitDenial` holds the reason if this user may not save it.
- `subNavigation` holds the links to the other pages of a cluster.

Open a [record page](../resources/record-pages.md) with `page`, and save it with `savePage`. Both take the page's class and the record.

### Testing a render hook

If a [render hook](../customization/render-hooks.md) computes its values on each request, check them with `assertRenderHookProps`. It compares the values with the schema file of the component. Pass the name of the component, the path of the schema file and the page to visit, as in `assertRenderHookProps('ProductSales', resource_path('js/halogen/product-sales.schema.json'), "products/{$product->id}/edit")`. This needs [`opis/json-schema`](plugins-and-apis.md).

## Available methods

| Option | Method | Does |
|---|---|---|
| Open a page | `index`, `create`, `show`, `edit` | Open a page of the resource. |
| Address | The address | Get the address of a page. |
| Read a page | `assertComponent` | Check the page by your model's fields. |
| Page values | `prop`, `assertProp`, `assertMissingProp` | Check any value of the page. |
| List query | `search`, `sort`, `filter`, `tab`, `query` | Search, sort and filter the list. |
| Lens, parent | `lens`, `under` | Open a lens, a nested resource or a cluster. |
| Global search | `globalSearch` | Search the whole panel. |
| Rows | `assertCanSeeTableRecords`, `assertCanNotSeeTableRecords`, `assertCountTableRecords`, `recordKeys` | Check the rows and how many match. |
| Columns, filters | `assertTableColumnExists`, `assertTableColumnDoesNotExist`, `assertTableFilterExists`, `assertTableColumnState` | Check what the list has. |
| Late rows | `index` | Load what the page leaves for later. |
| Saved views | `saveView`, `updateView`, `deleteView`, `savedView`, `savedViews`, `assertSavedViewMissing` | Test a saved view. |
| Cells, order | `updateColumn`, `reorder`, `move` | Change a cell, the order of the rows or a row's place in a tree. |
| Save | `store`, `update`, `autosave`, `assertSaved` | Save a record. |
| Form values | `submitted` | Send the form as the browser does. |
| Errors | `assertInvalid` | Check the messages on the form. |
| Check without saving | `validate` | Validate and save nothing. |
| Field | `assertFormFieldExists`, `assertFormFieldDoesNotExist` | Read a field, or check that it's there. |
| Field state | `assertFormFieldVisible`, `assertFormFieldHidden`, `assertFormFieldEnabled`, `assertFormFieldDisabled`, `assertFormFieldReadOnly` | Check how a field shows. |

| Change a field | `formState` | Change a field that updates others. |
| Field changes | `assertJsonPath`, `assertJsonMissingPath` | Check what the change filled. |
| Choices | `options` | Read the choices of a select. |
| Create a choice | The address | Create or edit a choice. |
| Upload | The address | Send a file. |
| View page | `assertProp`, `assertMissingProp` | Check a value on the View page. |

| Related records | `relationManager` | Test a relation manager. |
| Row permissions | `assertRecordAllowed`, `assertRecordForbidden` | Check what the user may do with a row. |

| Snapshot | `assertSchemaSnapshot` | Compare what a role sees with a file. |
| Export | `export`, `exportRows` | Test an export. |
| Queued export | `assertDatabaseNotificationSent` | Test an export in the queue. |
| Export format | `FakeExportFormat`, `assertWrote`, `assertNothingWritten` | Stand in for your own format. |
| Import | `import` | Test an import. |

| Pages | `get`, `page`, `savePage` | Open and save a page. |
| Widgets | `widgetData`, `assertWidgetVisible`, `assertWidgetHidden` | Check a widget. |
| Render hook | `assertRenderHookProps` | Check the values of a render hook. |
