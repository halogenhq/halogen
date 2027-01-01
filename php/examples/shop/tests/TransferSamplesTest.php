<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\Tag;
use Docs\Exports;
use Docs\Imports;
use Docs\Relations;
use Halogen\RelationManager;
use Halogen\Resource;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use OpenSpout\Common\Entity\Row;
use OpenSpout\Writer\XLSX\Writer;
use PHPUnit\Framework\AssertionFailedError;
use Symfony\Component\HttpFoundation\Response;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

// The samples of the pages on exports and imports.

beforeEach(function () {
    config(['filesystems.disks.exports' => ['driver' => 'local', 'root' => storage_path('exports')], 'filesystems.disks.imports' => ['driver' => 'local', 'root' => storage_path('imports')]]);
    Storage::fake('local');
    Storage::fake('exports');
    Storage::fake('imports');
    actingAs(member(Role::Admin));
});

/** @param \Halogen\Resource<*> $sample */
function transfers(Resource $sample, bool $hasBell = true): void
{
    app()->instance($sample::class, $sample);
    $others = array_filter(
        [ProductResource::class, CategoryResource::class, CustomerResource::class, OrderResource::class, OrderItemResource::class, TagResource::class],
        fn (string $resource): bool => (new $resource)->model() !== $sample->model(),
    );
    $panel = ServesPanel::panel()->resources([$sample::class, ...array_values($others)]);
    ServesPanel::serve($hasBell ? $panel->databaseNotifications() : $panel);
}

/** @param class-string<RelationManager<Customer, *>> $manager */
function ledger(string $manager): Customer
{
    transfers(new class($manager) extends Relations\CustomerResource
    {
        /** @param class-string<RelationManager<Customer, *>> $orders */
        public function __construct(private readonly string $orders) {}

        public function relationManagers(): array
        {
            return [$this->orders];
        }
    });

    return Customer::query()->whereHas('orders')->firstOrFail();
}

/**
 * @param  TestResponse<Response>  $answer
 * @return list<list<string>>
 */
function table(TestResponse $answer): array
{
    $lines = explode("\r\n", trim(substr($answer->assertOk()->streamedContent(), 3)));

    return array_map(fn (string $line): array => array_map(strval(...), str_getcsv($line, escape: '')), $lines);
}

/**
 * @param  array<string, mixed>  $asked
 * @return TestResponse<Response>
 */
function download(string $list, array $asked = []): TestResponse
{
    return get((string) post("/admin/{$list}/exports", $asked)->assertRedirect()->headers->get('Location'));
}

/**
 * @param  array<string, mixed>  $options
 * @return TestResponse<Response>
 */
function upload(string $list, string $file, array $options = []): TestResponse
{
    return post("/admin/{$list}/imports", ['file' => UploadedFile::fake()->createWithContent('rows.csv', $file), 'options' => json_encode($options)])->assertSessionHasNoErrors();
}

/** @return array<mixed> What the bell's message says. */
function bell(): array
{
    /** @var array<mixed> */
    return member(Role::Admin)->notifications()->sole()->data;
}

it('declares what a panel can serve', function (string $sample) {
    /** @var class-string<\Halogen\Resource<*>> $sample */
    expect(fn () => transfers(new $sample))->not->toThrow(Throwable::class);
})->with([
    Exports\ProductResource::class, Exports\OrderResource::class, Exports\CustomerResource::class,
    Exports\Columns\ProductResource::class, Exports\State\ProductResource::class, Exports\Unselected\ProductResource::class,
    Exports\Formulas\ProductResource::class, Exports\PriceList\ProductResource::class, Exports\Workbook\ProductResource::class,
    Exports\Formats\ProductResource::class, Exports\Selected\ProductResource::class, Exports\Limits\ProductResource::class,
    Exports\Queued\ProductResource::class, Imports\ProductResource::class, Imports\CustomerResource::class,
    Imports\Categories\ProductResource::class, Imports\Fill\CustomerResource::class, Imports\Limits\CustomerResource::class,
    Imports\Options\CustomerResource::class, Imports\Prices\ProductResource::class, Imports\Encoding\CustomerResource::class,
]);

it('builds the dialogs that the previews show', function (string $id, string $sample) {
    /** @var TestCase $this */
    /** @var class-string<\Halogen\Resource<*>> $sample */
    transfers(new $sample);
    /** @var array{resource: array{table: array<string, mixed>}, headerActions: list<array<string, mixed>>} $scene */
    $scene = decoded(json_decode((string) file_get_contents(scene($id))));
    $page = $this->panel()->resource($sample)->index();
    /** @var array{table: array<string, mixed>} $shown */
    $shown = decoded($page->prop('resource'));

    $transfer = array_intersect_key($scene['resource']['table'], ['columns' => true, 'exporter' => true, 'importer' => true]);
    expect(array_intersect_key($shown['table'], $transfer))->toEqual($transfer)
        ->and(array_column(decoded($page->prop('headerActions')), 'label'))->toBe(array_column($scene['headerActions'], 'label'));
})->with([
    ['resources/exports/1', Exports\ProductResource::class],
    ['resources/exports/3', Exports\Workbook\ProductResource::class],
    ['resources/exports/9', Exports\PriceList\ProductResource::class],
    ['resources/exporting/selection', Exports\Unselected\ProductResource::class],
    ['resources/exports/imports-1', Imports\CustomerResource::class],
    ['resources/exports/imports-4', Imports\Options\CustomerResource::class],
]);

it('writes the columns of the table and those of the export', function () {
    $product = Product::query()->whereHas('orderItems')->firstOrFail();
    $product->forceFill(['status' => ProductStatus::Active, 'price' => '19.90', 'stock' => 4])->save();
    $asked = ['keys' => [$product->slug]];

    $product->tags()->sync(Tag::query()->limit(2)->pluck('id'));

    transfers(new Exports\Columns\ProductResource);
    $rows = table(download('products', $asked));
    expect($rows[0])->toBe(['Name', 'Category', 'Price (USD)', 'Stock', 'SKU', 'Status', 'Units sold', 'Description'])
        ->and(array_combine($rows[0], $rows[1]))->toMatchArray(['Price (USD)' => '$19.90', 'SKU' => $product->sku, 'Status' => 'ACTIVE', 'Units sold' => (string) $product->orderItems()->sum('quantity')]);

    transfers(new Exports\State\ProductResource);
    $rows = table(download('products', $asked));
    expect(array_combine($rows[0], $rows[1]))->toMatchArray(['To order' => '6', 'Tags' => $product->tags->pluck('name')->join('; ')]);

    transfers(new Exports\PriceList\ProductResource);
    expect(table(download('products', [...$asked, 'options' => ['discount' => 10]]))[1][1])->toBe('17.91');
});

it('adds up related records', function () {
    transfers(new Exports\CustomerResource);
    $customer = Customer::query()->whereHas('orders')->firstOrFail();
    [$header, $row] = table(download('customers', ['keys' => [(string) $customer->id]]));

    expect($header)->toBe(['Name', 'Orders', 'Spent', 'Average order'])
        ->and($row[1])->toBe((string) $customer->orders()->count())
        ->and((float) $row[2])->toEqualWithDelta((float) $customer->orders()->sum('total'), 0.01);
});

it('puts a quote before a formula', function () {
    $product = Product::query()->firstOrFail();
    $product->forceFill(['name' => '=1+1', 'sku' => '=2+2'])->save();
    transfers(new Exports\Formulas\ProductResource);
    $row = table(download('products', ['keys' => [$product->slug]]))[1];

    expect($row[0])->toBe("'=1+1")->and(end($row))->toBe('=2+2');
});

it('writes a format of its own', function () {
    transfers(new Exports\Formats\ProductResource);
    $product = Product::query()->with('category')->firstOrFail();
    $line = trim(download('products', ['format' => 'json-lines', 'keys' => [$product->slug]])->assertOk()->assertDownload('products.jsonl')->streamedContent());

    expect(json_decode($line, true))->toEqual(['name' => $product->name, 'category__name' => $product->category?->name, 'price' => (float) $product->price, 'stock' => $product->stock]);
});

it('writes a workbook and a queued file behind the bell', function (Resource $sample, array $asked, string $disk) {
    transfers($sample);
    post('/admin/products/exports', $asked)->assertRedirect();

    expect(bell())->toMatchArray(['title' => 'Export ready'])->and(Storage::disk($disk)->allFiles())->toHaveCount(1);
    $url = data_get(bell(), 'actions.0.url');
    get(is_string($url) ? $url : '')->assertDownload();
})->with([
    'a workbook' => [fn () => new Exports\Workbook\ProductResource, ['format' => 'xlsx'], 'local'],
    'every file' => [fn () => new Exports\Queued\ProductResource, [], 'exports'],
]);

it('downloads a workbook at once where the panel has no bell', function () {
    transfers(new Exports\Workbook\ProductResource, hasBell: false);
    download('products')->assertDownload('products.xlsx');
});

it('refuses an always queued export without a bell', function () {
    expect(fn () => transfers(new Exports\Queued\ProductResource, hasBell: false))->toThrow(AssertionFailedError::class, 'databaseNotifications()');
});

it('offers the export of the selection in the toolbar alone', function () {
    /** @var TestCase $this */
    transfers(new Exports\Selected\ProductResource);
    $page = $this->panel()->resource(Exports\Selected\ProductResource::class)->index()->assertBulkActionVisible('export');

    expect($page->prop('headerActions'))->toBeEmpty();
});

it('places both buttons in a header of its own', function () {
    /** @var TestCase $this */
    transfers(new Exports\OrderResource);
    $page = $this->panel()->resource(Exports\OrderResource::class)->index();

    expect(array_column(decoded($page->prop('headerActions')), 'name'))->toBe(['export', 'import']);
});

it('keeps the export from the staff', function () {
    Gate::policy(Customer::class, Exports\CustomerPolicy::class);
    transfers(new Exports\CustomerResource);
    ServesPanel::signIn(Role::Staff);
    post('/admin/customers/exports')->assertForbidden();
});

it('exports and imports the orders of the customer alone', function () {
    $customer = ledger(Exports\CustomerOrders::class);
    expect(table(download("customers/{$customer->id}/relations/orders")))->toHaveCount($customer->orders()->count() + 1);

    $customer = ledger(Imports\CustomerOrders::class);
    upload("customers/{$customer->id}/relations/orders", "Number,Total,Shipping country,Placed at\nN-1,20,Canada,2026-12-01T10:00:00Z");
    expect(Order::query()->where('number', 'N-1')->sole()->customer_id)->toBe($customer->id);
});

it('updates the customers that it knows and creates the others', function () {
    transfers(new Imports\CustomerResource);
    $known = Customer::query()->firstOrFail();
    $known->forceFill(['phone' => '555-0123'])->save();
    upload('customers', "Name,E-mail,Phone,Country\nMai Pham,{$known->email},,Vietnam\nSam Rivera,sam@example.com,555-0100,Canada\nNobody,not an address,555-0199,Canada");

    expect($known->refresh()->only('name', 'phone'))->toBe(['name' => 'Mai Pham', 'phone' => '555-0123'])
        ->and(Customer::query()->where('email', 'sam@example.com')->sole()->phone)->toBe('555-0100')
        ->and(bell())->toMatchArray(['title' => 'Import finished', 'body' => '2 rows imported. 1 row failed.']);
    $url = data_get(bell(), 'actions.0.url');
    $failures = (string) get(is_string($url) ? $url : '')->assertOk()->getContent();
    expect($failures)->toContain('not an address')
        ->and(str_contains($failures, '555-0199'))->toBeFalse();
});

it('reads the price list of a supplier', function () {
    transfers(new Imports\ProductResource);
    [$first, $second] = Product::query()->limit(2)->get()->all();
    $second->forceFill(['stock' => 7])->save();
    upload('products', "Northwind;;\nPrices of December;;\nItem number;Price;Qty\n{$first->sku};1.299,50;12\n{$second->sku};5,00;\nNEW-1;5,00;1");

    expect($first->refresh()->only('price', 'stock'))->toBe(['price' => '1299.50', 'stock' => 12])
        ->and($second->refresh()->only('price', 'stock'))->toBe(['price' => '5.00', 'stock' => 7])
        ->and(Product::query()->where('sku', 'NEW-1')->exists())->toBeFalse();
});

it('finds the category and the tags by their names', function () {
    transfers(new Imports\Categories\ProductResource);
    $none = Category::query()->forceCreate(['name' => 'Uncategorized', 'slug' => 'uncategorized']);
    $category = Category::query()->whereKeyNot($none->id)->firstOrFail();
    $kitchen = Tag::query()->forceCreate(['name' => 'Kitchen', 'slug' => 'kitchen']);
    $gifts = Tag::query()->forceCreate(['name' => 'Gifts, wrapped', 'slug' => 'gifts-wrapped']);
    upload('products', "Name,Category,Tags\nCopper pan,{$category->name},\"Kitchen, \"\"Gifts, wrapped\"\"\"\nTin pan,Tinware,");

    $pan = Product::query()->where('name', 'Copper pan')->sole();
    expect($pan->category_id)->toBe($category->id)
        ->and($pan->tags()->allRelatedIds()->sort()->values()->all())->toBe([$kitchen->id, $gifts->id])
        ->and(Product::query()->where('name', 'Tin pan')->sole()->category_id)->toBe($none->id);
});

it('fills what the file lacks', function () {
    $file = "Name,Email,Country\nMai Pham,mai@example.com,Vietnam";
    transfers(new Imports\Fill\CustomerResource);
    upload('customers', $file);
    $mai = Customer::query()->where('email', 'mai@example.com')->sole();
    expect($mai->country)->toBe('Canada');
    $mai->delete();

    transfers(new Imports\Options\CustomerResource);
    upload('customers', $file, ['discount' => 15]);
    expect(Customer::query()->where('email', 'mai@example.com')->sole()->discount)->toBe(15);
});

it('reads a price as the user says', function () {
    transfers(new Imports\Prices\ProductResource);
    $product = Product::query()->firstOrFail();
    upload('products', "Sku;Price\n{$product->sku};1.299,50", ['decimal_comma' => true]);
    expect($product->refresh()->price)->toBe('1299.50');
    upload('products', "Sku;Price\n{$product->sku};1,399.50", ['decimal_comma' => false]);
    expect($product->refresh()->price)->toBe('1399.50');
});

it('reads the first sheet of a workbook', function () {
    transfers(new Imports\CustomerResource);
    $path = (string) tempnam(sys_get_temp_dir(), 'xlsx');
    $writer = new Writer;
    $writer->openToFile($path);
    $writer->addRow(Row::fromValues(['Name', 'Email', 'Country']));
    $writer->addRow(Row::fromValues(['Mai Pham', 'mai@example.com', 'Vietnam']));
    $writer->close();
    upload('customers', (string) file_get_contents($path));

    expect(Customer::query()->where('email', 'mai@example.com')->sole()->country)->toBe('Vietnam');
});

it('tells of a queued export through a faked notification', function () {
    Notification::fake();
    transfers(new Exports\Queued\ProductResource);
    post('/admin/products/exports')->assertRedirect();

    TestCase::assertDatabaseNotificationSent(member(Role::Admin), 'Export ready');
});
