<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\Tag;
use Docs\Authorization;
use Docs\Labels\Filtered;
use Docs\Labels\NewOrderLinks;
use Docs\Labels\Queue;
use Docs\Nested;
use Docs\Nested\ItemLinks;
use Docs\Pages\Focused;
use Docs\Pages\Redirect;
use Docs\RecordPages;
use Docs\RecordPages\Orders\OrderLinks;
use Docs\RecordPages\Search\SearchPage;
use Docs\RecordPages\Shelf\ShelfPage;
use Docs\RecordPages\StockLinks;
use Docs\RecordPages\StockPage;
use Docs\SeveralLists;
use Halogen\PanelProvider;
use Halogen\PanelResources;
use Halogen\RecordPage;
use Halogen\Schema\Status;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;
use Tests\ProductPageResource;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

// The samples of nested resources, record pages, links and the pages that a resource leaves out.

it('keeps the items of an order under it', function () {
    /** @var TestCase $this */
    serveWithShop(Nested\OrderResource::class, Nested\OrderItemResource::class);
    ServesPanel::signIn(Role::Staff);
    [$order, $other] = Order::query()->has('items')->limit(2)->get()->all();
    $items = $this->panel()->resource(Nested\OrderItemResource::class)->under($order);
    $product = Product::query()->firstOrFail();

    $items->store(['product_id' => $product->id, 'quantity' => 2, 'unit_price' => '3'])->assertSaved();
    expect($order->items()->latest('id')->firstOrFail()->product_id)->toBe($product->id);
    $items->index()->assertCanSeeTableRecords(...$order->items()->get()->all());
    get("/admin/orders/{$other->number}/order-items/{$order->items()->firstOrFail()->id}/edit")->assertNotFound();
    expect((new ItemLinks)->to($order))->toEndWith("/admin/orders/{$order->number}/order-items")
        ->and(data_get($this->panel()->resource(Nested\OrderResource::class)->edit($order)->prop('subNavigation'), '*.label'))->toBe(['View', 'Edit', 'Items']);
});

it('reports what a colleague may do, and refuses one whose address is not verified', function () {
    /** @var TestCase $this */
    app()->bind(ProductResource::class, Authorization\Named\ProductResource::class);
    ServesPanel::serve(Authorization\Verified\AdminPanelProvider::class);
    ServesPanel::signIn(Role::Admin);
    get('/admin/products')->assertOk();
    $report = app(Authorization\AccessReport::class);
    $staff = member(Role::Staff);

    expect($report->of($staff))->toContain('products: ProductPolicy::view_any allowed', 'products: ProductPolicy::view_cost denied', 'products: ProductPolicy::update depends on the record');
    $admin = member(Role::Admin);
    $product = Product::query()->firstOrFail();
    get("/admin/products/{$product->slug}/edit")->assertOk();
    $admin->forceFill(['email_verified_at' => null])->save();
    actingAs($admin->refresh())->get("/admin/products/{$product->slug}/edit")->assertForbidden();
    get('/admin/products/create')->assertForbidden();
});

it('adds an action, a column and a filter to several lists', function () {
    $serve = fn (PanelProvider $provider) => ServesPanel::serve($provider->panel()->resources([OrderResource::class, OrderItemResource::class, CustomerResource::class, ProductResource::class, CategoryResource::class, TagResource::class]));
    ServesPanel::signIn(Role::Admin);
    $serve(new SeveralLists\AdminPanelProvider(app()));
    $customer = Customer::query()->firstOrFail();
    $page = get('/admin/customers')->assertOk();
    expect(collect((array) $page->inertiaProps('resource.table.columns'))->last())->toMatchArray(['name' => 'changes', 'placeholder' => '0'])
        ->and(data_get(get('/admin/tags')->inertiaProps('resource'), 'table.columns.*.name'))->not->toContain('changes');
    post("/admin/customers/{$customer->id}/actions/flag-for-admin", ['input' => []])->assertRedirect();

    $serve(new SeveralLists\Placed\AdminPanelProvider(app()));
    $product = Product::query()->firstOrFail();
    post('/admin/products/actions/request-review', ['input' => []])->assertRedirect();
    post('/admin/products/bulk-actions/flag-selection', ['keys' => [$product->slug], 'input' => []])->assertRedirect();
    $titles = DB::table('notifications')->pluck('data')->implode(' ');
    expect($titles)->toContain("flagged Customer {$customer->id}", 'asked you to review Products', "flagged Product {$product->slug}");

    $tag = Tag::query()->forceCreate(['id' => 1, 'name' => 'Wireless', 'slug' => 'wireless']);
    $product->tags()->attach($tag);
    foreach ([[new SeveralLists\Tagged\AdminPanelProvider(app()), 'filter[tagged][]=1'], [new SeveralLists\Fixed\AdminPanelProvider(app()), 'filter[tagged]=1']] as [$provider, $query]) {
        $serve($provider);
        expect(data_get(get("/admin/products?{$query}")->assertOk()->inertiaProps('records'), 'data.*.id'))->toBe([$product->id]);
    }
});

it('counts the items of the order that is open', function () {
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->has('items')->firstOrFail();
    serveWithShop(OrderResource::class, Nested\Badge\OrderItemResource::class);
    get('/admin/orders')->assertOk();
    $items = app(PanelResources::class)->get(Nested\Badge\OrderItemResource::class)->under($order);
    assert($items instanceof Nested\Badge\OrderItemResource);

    expect($items->navigationBadge()?->label)->toBe((string) $order->items()->count());
});

it('lets the whole team count the stock', function () {
    /** @var TestCase $this */
    Gate::policy(Product::class, RecordPages\ProductPolicy::class);
    serveWithShop(RecordPages\ProductResource::class);
    ServesPanel::signIn(Role::Staff);
    $product = Product::query()->firstOrFail();
    $products = $this->panel()->resource(RecordPages\ProductResource::class);

    $products->edit($product)->assertForbidden();
    $products->page(StockPage::class, $product)->assertProp('record.stock', $product->stock);
    $products->savePage(StockPage::class, $product, ['stock' => 7])->assertNotified(Status::Success, "{$product->name} restocked.");
    expect($product->refresh()->stock)->toBe(7)
        ->and((new StockLinks)->to($product))->toEndWith("/admin/products/{$product->slug}/stock");
});

/** @param class-string<RecordPage<Product, *>> $page */
function servePage(string $page): void
{
    app()->bind(ProductPageResource::class, fn (): ProductPageResource => new ProductPageResource($page));
    serveWithShop(ProductPageResource::class);
}

it('names a page of a record', function () {
    /** @var TestCase $this */
    servePage(SearchPage::class);
    ServesPanel::signIn(Role::Admin);
    $product = Product::query()->firstOrFail();

    $page = $this->panel()->resource(ProductPageResource::class)->page(SearchPage::class, $product);
    expect($page->url)->toBe("/admin/products/{$product->slug}/seo")
        ->and(json_encode($page->props))->toContain('Search engines', 'What people read about the product before they open it.')
        ->and($page->prop('page.title'))->toBe("{$product->name} on search engines");
});

it('heads the page of a record with its actions, a text and a widget', function () {
    /** @var TestCase $this */
    servePage(RecordPages\Header\SearchPage::class);
    ServesPanel::signIn(Role::Admin);
    $product = Product::query()->firstOrFail();

    $page = $this->panel()->resource(ProductPageResource::class)->page(RecordPages\Header\SearchPage::class, $product);
    expect(data_get($page->props, 'page.headerActions.*.name'))->toBe(['edit', 'toggle-featured', 'open-in-the-shop'])
        ->and($page->prop('actionStates.open-in-the-shop.url'))->toBe("https://shop.example.com/{$product->slug}")
        ->and($page->prop('page.subheading'))->toBe('What people read about the product before they open it.')
        ->and(data_get($page->props, 'headerWidgets.*.name'))->toBe(['units-sold']);
});

it('moves a product to another shelf', function () {
    /** @var TestCase $this */
    Storage::fake('public');
    servePage(ShelfPage::class);
    ServesPanel::signIn(Role::Admin);
    [$product, $other] = Product::query()->limit(2)->get()->all();
    $products = $this->panel()->resource(ProductPageResource::class);
    $input = ['sku' => $product->sku, 'category_id' => $other->category_id, 'manual' => null];

    $products->savePage(ShelfPage::class, $product, [...$input, 'sku' => $other->sku])->assertInvalid('sku');
    $products->savePage(ShelfPage::class, $product, $input)->assertSaved();
    expect($product->refresh()->category_id)->toBe($other->category_id);
});

it('builds the page of a record that the preview shows', function (string $page, string $id) {
    /** @var TestCase $this */
    /** @var class-string<RecordPage<Product, *>> $page */
    Gate::policy(Product::class, RecordPages\ProductPolicy::class);
    servePage($page);
    ServesPanel::signIn(Role::Admin);
    $scene = decoded(json_decode((string) file_get_contents(scene($id))));

    expect($this->panel()->resource(ProductPageResource::class)->page($page, Product::query()->firstOrFail())->prop('page.form'))->toEqual($scene['form']);
})->with([
    [StockPage::class, 'resources/record-pages/1'],
    [ShelfPage::class, 'resources/record-pages/2'],
]);

it('gives the orders of a customer a page', function () {
    /** @var TestCase $this */
    serveWithShop(RecordPages\Orders\CustomerResource::class, OrderResource::class);
    ServesPanel::signIn(Role::Staff);
    $customer = Customer::query()->has('orders')->firstOrFail();
    get("/admin/customers/{$customer->id}/orders")->assertOk();

    expect((new OrderLinks)->of($customer))->toEndWith("/admin/customers/{$customer->id}/orders");
});

it('returns to the list once a customer is created', function () {
    /** @var TestCase $this */
    serveWithShop(Redirect\CustomerResource::class);
    ServesPanel::signIn(Role::Staff);

    $this->panel()->resource(Redirect\CustomerResource::class)->store(['name' => 'Mai Pham', 'email' => 'mai@example.com', 'country' => 'Vietnam'])->assertRedirect('/admin/customers');
});

it('leaves out the buttons to the next customer', function () {
    /** @var TestCase $this */
    serveWithShop(Focused\CustomerResource::class);
    ServesPanel::signIn(Role::Staff);
    $customer = Customer::query()->firstOrFail();

    $this->panel()->get("customers/{$customer->id}/edit?list=".urlencode('sort=name'))->assertMissingProp('recordNavigation');
});

it('gives the packing team a list of its own', function () {
    /** @var TestCase $this */
    ServesPanel::serve(Queue\Snippets::queue()->resources([CustomerResource::class]));
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->where('status', OrderStatus::Processing)->firstOrFail();
    $pending = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $queue = $this->panel()->resource(Queue\PackingQueue::class);

    $queue->index()->assertCanSeeTableRecords($order)->assertCountTableRecords(Order::query()->where('status', OrderStatus::Processing)->count());
    get('/admin/packing-queue/create')->assertNotFound();
    $this->panel()->resource(Queue\OrderResource::class)->search($pending->number)->index()->assertCanSeeTableRecords($pending);
    expect(Queue\PackingQueue::indexUrl())->toEndWith('/admin/packing-queue');
});

it('starts an order with a customer', function () {
    /** @var TestCase $this */
    ServesPanel::signIn(Role::Staff);
    $customer = Customer::query()->firstOrFail();
    get('/admin/orders')->assertOk();

    get((new NewOrderLinks)->for($customer))->assertOk()->assertSee($customer->name);
});

it('leads from a category to its products', function () {
    serveWithShop(Filtered\CategoryResource::class);
    ServesPanel::signIn(Role::Staff);
    $product = Product::query()->firstOrFail();
    $link = "/admin/products?filter%5Bcategory%5D={$product->category_id}";

    expect((string) json_encode(get('/admin/categories')->assertOk()->inertiaProps(), JSON_UNESCAPED_SLASHES))->toContain($link)
        ->and(get($link)->assertOk()->inertiaProps('records.data'))->toHaveCount(Product::query()->where('category_id', $product->category_id)->count());
});
