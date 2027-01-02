<?php

declare(strict_types=1);

use App\Admin\Actions as Shop;
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Mail\Announcement;
use App\Mail\OrderConfirmation;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Docs\Actions;
use Docs\ActivityLog;
use Docs\BulkActions;
use Docs\CommandPalette;
use Docs\Modals;
use Docs\Policies;
use Docs\RelatedValues\SignForDelivery;
use Docs\Results;
use Docs\Users;
use Halogen\Action\ActionResult;
use Halogen\Action\BoundActions;
use Halogen\Action\Fail;
use Halogen\Action\HasDefinition;
use Halogen\Action\Page;
use Halogen\Action\Skip;
use Halogen\Declarations;
use Halogen\Http\ActionSchema;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceActions;
use Halogen\PanelPage;
use Halogen\Resource;
use Halogen\Schema\Status;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Storage;
use Tests\ActionSampleResource;

use function Pest\Laravel\actingAs;

/** @return array<string, array{string, string}> Each sample's file and ID, by its ID. */
function actionSamples(): array
{
    $samples = [];
    foreach (glob(dirname(__DIR__).'/docs/actions/*.php') ?: [] as $file) {
        preg_match_all('/\'([\w-]+(?:\/[\w-]+)+)\' =>/', (string) file_get_contents($file), $returned);
        foreach ($returned[1] as $id) {
            $samples["{$id} in ".basename($file)] = [$file, $id];
        }
    }

    return $samples;
}

function actionSample(string $file, string $id): ActionSampleResource
{
    $samples = require $file;
    $models = [
        'actions/built-in-actions/visibility' => Product::class,
        'actions/modals/long-form' => Customer::class,
        'actions/modals/slide-over' => Product::class,
        'actions/placing-actions/url-actions-1' => Customer::class,
        'actions/placing-actions/url-actions-2' => Customer::class,
        'actions/placing-actions/url-actions-3' => Category::class,
        'actions/placing-actions/url-actions-5' => Product::class,
        'actions/reference/built-in-actions-2' => Product::class,
    ];

    return new ActionSampleResource($models[$id] ?? Order::class, $samples[$id], isOfList: $id === 'actions/placing-actions/url-actions-5', hasItems: $id === 'actions/built-in-actions/copied-items');
}

/** @param \Halogen\Resource<*> $resource */
function checkActions(Resource $resource): void
{
    $others = [new OrderResource, new CustomerResource, new ProductResource, new CategoryResource, new OrderItemResource, new TagResource];
    app(Declarations::class)->checkWithSchema([$resource, ...array_values(array_filter($others, fn (Resource $other): bool => $other->model() !== $resource->model()))]);
}

/** @return array<array-key, mixed> */
function actionsOf(ActionSampleResource $resource, bool $isOfSelection = false): array
{
    $actions = app(ResourceActions::class);
    $placed = array_filter([$isOfSelection ? $actions->ofToolbar($resource) : $actions->ofRows($resource), $actions->ofHeader($resource, Page::Index), $actions->ofHeader($resource, Page::View)], fn (BoundActions $bound): bool => $bound->items !== []);

    return array_merge([], ...array_map(fn (BoundActions $bound): array => decoded(app(ActionSchema::class)->of($resource, $bound)), array_values($placed)));
}

/** @return array{actions?: list<mixed>, resource: array{table: array{recordActions: list<mixed>, toolbarActions: list<mixed>}}} */
function actionScene(string $id): array
{
    /** @var array{actions?: list<mixed>, resource: array{table: array{recordActions: list<mixed>, toolbarActions: list<mixed>}}} */
    return decoded(json_decode((string) file_get_contents(scene($id))));
}

beforeEach(function () {
    Gate::policy(Order::class, Policies\OrderPolicy::class);
    actingAs(member(Role::Admin))->get('/admin/orders');
});

it('places what a panel can serve', function (string $file, string $id) {
    $resource = actionSample($file, $id);
    checkActions($resource);

    expect($resource->model())->toBeString();
})->with(actionSamples(...));

it('places the actions that its preview shows', function (string $file, string $id) {
    $scene = actionScene($id);
    $table = $scene['resource']['table'];
    $isOfSelection = $id === 'actions/bulk-actions/2';

    expect(actionsOf(actionSample($file, $id), $isOfSelection))->toEqual($isOfSelection ? $table['toolbarActions'] : $scene['actions'] ?? $table['recordActions']);
})->with(fn (): array => array_filter(actionSamples(), fn (array $sample): bool => is_file(scene($sample[1]))));

it('shows the button and the modal that its preview shows', function (string $action, string $id) {
    /** @var class-string<HasDefinition<Model, *>> $action */
    expect(actionsOf(ActionSampleResource::of($action), $id === 'actions/bulk-actions/3'))->toEqual($id === 'actions/bulk-actions/3' ? actionScene($id)['resource']['table']['toolbarActions'] : actionScene($id)['actions'] ?? null);
})->with([
    [Actions\CancelOrder::class, 'actions/index/write-an-action-2'],
    [Actions\CancelStaleOrders::class, 'actions/placing-actions/2'],
    [BulkActions\PutOnSale::class, 'actions/bulk-actions/3'],
    [Modals\Restock::class, 'actions/modals/1'],
    [Modals\CancelOrder::class, 'actions/modals/confirmation-1'],
    [Modals\Heading\CancelOrder::class, 'actions/modals/confirmation-3'],
    [Modals\RefundOrder::class, 'actions/modals/confirmation-4'],
    [Users\Profile\CancelOrder::class, 'users-and-access/profile/password-confirmation-1'],
    [Modals\Fixed\ChangeCustomer::class, 'actions/modals/3'],
    [Modals\AddPhotos::class, 'actions/modals/4'],
    [Modals\TakePhoneOrder::class, 'actions/modals/5'],
    [Modals\MarkAsShipped::class, 'actions/modals/appearance'],
    [Modals\Footer\Restock::class, 'actions/modals/6'],
]);

it('gives an action its keys', function (string $action, string $keys) {
    /** @var class-string<HasDefinition<Model, *>> $action */
    expect(data_get(actionsOf(ActionSampleResource::of($action)), '0.keyBindings'))->toBe($keys);
})->with([
    [CommandPalette\MarkAsShipped::class, 's'],
    [CommandPalette\Several\MarkAsShipped::class, 'shift+s mod+alt+enter'],
]);

it('declares what a resource can place', function (string $action) {
    /** @var class-string<HasDefinition<Model, *>> $action */
    $resource = ActionSampleResource::of($action);
    checkActions($resource);

    expect($resource->model())->toBeString();
})->with([
    Actions\ArchiveOrder::class,
    Actions\BookPickup::class,
    Actions\Denied\Restock::class,
    Actions\DownloadPackingSlip::class,
    Actions\DownloadPickingList::class,
    Actions\DownloadStockList::class,
    Actions\OpenInvoice::class,
    Actions\ResendConfirmation::class,
    Actions\Shared\CancelOrder::class,
    Actions\ShipOrder::class,
    Actions\Shortcut\MarkAsShipped::class,
    Actions\ToggleFeatured::class,
    ActivityLog\RotateKey::class,
    ActivityLog\SetReorderPoint::class,
    BulkActions\ChangeCategory::class,
    BulkActions\CopyCategoryToSelected::class,
    BulkActions\EmailCustomers::class,
    BulkActions\MarkSelectedAsShipped::class,
    BulkActions\RefundSelected::class,
    BulkActions\Titles\MarkSelectedAsShipped::class,
    Modals\ChangeCustomer::class,
    Modals\Content\CancelOrder::class,
    Results\BookPickup::class,
    Results\CheckParcel::class,
    Results\Data\MoveProduct::class,
    Results\ShipWithCarrier::class,
    Results\ToggleFeatured::class,
    Shop\MarkAsShipped::class,
    Shop\MarkSelectedAsShipped::class,
]);

it('places actions in the headers of a resource', function (Resource $resource) {
    checkActions($resource);

    expect($resource->model())->toBe(Order::class);
})->with([[fn (): Resource => new Actions\Headers\OrderResource], [fn (): Resource => new Actions\Warehouse\OrderResource]]);

it('places actions in the header of a page', function (PanelPage $page) {
    $resource = new PageResource($page);
    app(Declarations::class)->checkWithSchema([$resource]);

    expect($resource->resolveHeaderActions(Page::Index))->not->toBe([]);
})->with([[fn (): PanelPage => new Actions\Stock], [fn (): PanelPage => new Actions\Menu\Stock]]);

it('shows the actions of each page that its preview shows', function () {
    $actions = app(ResourceActions::class)->ofHeader(new Actions\Headers\OrderResource, Page::Edit);

    expect(decoded(app(ActionSchema::class)->of(new Actions\Headers\OrderResource, $actions)))->toEqual(actionScene('actions/index/resource-headers')['actions'] ?? null);
});

it('runs what a sample does to its record', function () {
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $product = Product::query()->where('status', ProductStatus::Active)->firstOrFail();

    expect((new Results\CheckParcel)->handle($order)->notification?->toSchema()->title)->toBe("The payment hasn't cleared yet.");
    (new Shop\MarkAsShipped)->handle($order);
    expect($order->refresh()->status)->toBe(OrderStatus::Shipped)->and($order->shipped_at)->not->toBeNull();
    expect((new Results\CheckParcel)->handle($order)->notification?->toSchema()->status)->toBe(Status::Info);
    (new Modals\ChangeCustomer)->handle($order, new Modals\ChangeCustomerInput(9));
    expect($order->refresh()->customer_id)->toBe(9);
    (new Modals\CancelOrder)->handle($order);
    expect($order->refresh()->status)->toBe(OrderStatus::Cancelled);

    $stock = $product->stock;
    (new Modals\Restock)->handle($product, new Modals\RestockInput(5));
    (new Modals\Footer\RestockAndActivate)->handle($product, new Modals\Footer\RestockInput(5));
    (new Modals\AddPhotos)->handle($product, new Modals\AddPhotosInput(['products/a.jpg']));
    (new BulkActions\PutOnSale)->handle($product, new BulkActions\Discount(50));
    expect($product->refresh()->stock)->toBe($stock + 10)
        ->and($product->images)->toContain('products/a.jpg')
        ->and((float) $product->sale_price)->toBe(round((float) $product->price / 2, 2));
});

it('leaves out the orders that a refund has nothing to do for', function () {
    $refund = fn (OrderStatus $status, string $total) => (new BulkActions\RefundSelected)->handle(Order::query()->oldest('id')->firstOrFail()->forceFill(['status' => $status, 'total' => $total]));

    expect(fn () => $refund(OrderStatus::Pending, '10.00'))->toThrow(Skip::class, 'waiting for payment')
        ->and(fn () => $refund(OrderStatus::Shipped, '0.00'))->toThrow(Fail::class, 'nothing to refund');
    $refund(OrderStatus::Shipped, '10.00');
    expect(Order::query()->oldest('id')->firstOrFail()->status)->toBe(OrderStatus::Cancelled);
});

it('places a phone order', function () {
    $customer = Customer::query()->firstOrFail();
    $result = (new Modals\TakePhoneOrder)->handle($customer, new Modals\PhoneOrderInput('90002', '25.00', 'Canada', Carbon::parse('2026-12-01')));

    expect($customer->orders()->where('number', '90002')->exists())->toBeTrue()->and($result->redirect)->toContain('/orders/90002/edit');
});

it('copies a category to the products of the selection', function () {
    [$source, $other] = Product::query()->get()->unique('category_id')->take(2)->values()->all();
    (new BulkActions\CopyCategoryToSelected)->handle($source, new BulkActions\Selection([$source->slug, $other->slug]));

    expect($other->refresh()->category_id)->toBe($source->category_id);
});

it('moves a product to the chosen category', function () {
    [$source, $product] = Product::query()->get()->unique('category_id')->take(2)->values()->all();
    (new BulkActions\ChangeCategory)->handle($product, new BulkActions\ChangeCategoryInput($source->category_id));

    expect($product->refresh()->category_id)->toBe($source->category_id);
});

it('sends what a sample sends', function () {
    Mail::fake();
    Http::fake(['carrier.example/pickups' => Http::response('PU-1')]);
    $order = Order::query()->whereHas('customer')->firstOrFail();

    (new Actions\ResendConfirmation)->handle($order);
    (new BulkActions\EmailCustomers)->handle(Customer::query()->limit(2)->get(), new BulkActions\Message('News', 'Hello.'));
    (new Actions\BookPickup)->handle($order);

    Mail::assertQueued(OrderConfirmation::class);
    Mail::assertQueued(Announcement::class, fn (Announcement $mail): bool => count($mail->bcc) === 2);
    expect($order->refresh()->notes)->toBe('Pickup PU-1');
});

it('writes the packing slip of an order', function () {
    $order = Order::query()->has('items')->firstOrFail();
    $download = (new Actions\DownloadPackingSlip)->handle($order)->download;
    ob_start();
    $download?->sendContent();

    expect((string) ob_get_clean())->toContain("Order,{$order->number}")->toContain('Quantity,SKU');
});

it('opens the invoice of an order, or says that there is none', function () {
    Storage::fake('local');
    $order = Order::query()->firstOrFail();
    expect((new Actions\OpenInvoice)->handle($order)->notification?->toSchema()->title)->toBe('This order has no invoice yet.');

    Storage::disk('local')->put("invoices/{$order->number}.pdf", '%PDF-1.7');
    expect((new Actions\OpenInvoice)->handle($order)->download?->headers->get('Content-Disposition'))->toContain("invoice-{$order->number}.pdf");
});

it('writes one picking list of the selected orders, and the stock list of every product', function () {
    $order = Order::query()->has('items')->firstOrFail();
    $sent = function (ActionResult $result): string {
        ob_start();
        $result->download?->sendContent();

        return (string) ob_get_clean();
    };

    expect($sent((new Actions\DownloadPickingList)->handle(Order::query()->whereKey($order->getKey())->get())))
        ->toStartWith('Order,SKU,Quantity')->toContain("\n{$order->number},")
        ->and((new Actions\DownloadPickingList)->handle(new Collection)->download)->toBeNull()
        ->and($sent((new Actions\DownloadStockList)->handle()))->toStartWith('SKU,Stock')
        ->toContain((string) Product::query()->firstOrFail()->sku);
});

it('cancels the stale orders and archives what sold out', function () {
    Order::query()->firstOrFail()->forceFill(['status' => OrderStatus::Pending, 'placed_at' => now()->subYear()])->save();
    Product::query()->firstOrFail()->forceFill(['status' => ProductStatus::Active, 'stock' => 0])->save();

    (new Actions\CancelStaleOrders)->handle();
    (new Actions\ArchiveSoldOut)->handle();
    (new Actions\ChangeMyName)->handle(new Actions\ChangeMyNameInput('Olivia M.'));

    expect(Order::query()->where('status', OrderStatus::Pending)->where('placed_at', '<', now()->subDays(30))->exists())->toBeFalse()
        ->and(Product::query()->where('status', ProductStatus::Active)->where('stock', 0)->exists())->toBeFalse()
        ->and(User::query()->where('name', 'Olivia M.')->exists())->toBeTrue();
});

it('hands an action the file that its component uploads', function (string $action) {
    /** @var class-string<HasDefinition<Model, *>> $action */
    $resource = ActionSampleResource::of($action);
    checkActions($resource);

    expect(data_get(actionsOf($resource), '0.schema.0.upload'))->toEqual(['image' => true, 'maxSize' => 512]);
})->with([SignForDelivery::class]);
