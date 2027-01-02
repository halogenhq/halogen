<?php

declare(strict_types=1);

use App\Admin\Actions\MarkAsShipped;
use App\Admin\CategoryResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\RelationManagers\CustomerOrders;
use App\Admin\TagResource;
use App\Enums\OrderStatus;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\Note;
use App\Models\Order;
use App\Models\Product;
use App\Models\Supplier;
use App\Models\Teammate;
use Docs\Hooks\ProductTags;
use Docs\Policies\StorePolicy;
use Docs\RecordPages\ProductResource as ManagedProducts;
use Docs\Relations;
use Halogen\Action\AttachAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DissociateAction;
use Halogen\RelationManager;
use Halogen\Resource;
use Halogen\Schema\Status;
use Illuminate\Support\Facades\Gate;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

// The samples of the page on relation managers.

beforeEach(function () {
    foreach ([Supplier::class, Note::class, Teammate::class] as $model) {
        Gate::policy($model, StorePolicy::class);
    }
    actingAs(member(Role::Admin));
});

/** @param \Halogen\Resource<*> ...$resources */
function manages(Resource ...$resources): void
{
    foreach ($resources as $resource) {
        app()->instance($resource::class, $resource);
    }
    ServesPanel::serve(ServesPanel::panel()->resources(array_values(array_map(fn (Resource $resource): string => $resource::class, $resources))));
}

/** @param class-string<RelationManager<Supplier, *>> ...$managers */
function supplied(string ...$managers): Supplier
{
    manages(new Relations\SupplierResource(array_values($managers)), new ProductResource, new CategoryResource, new TagResource, new Relations\NoteResource);

    return Supplier::query()->forceCreate(['name' => 'Northwind', 'email' => 'sales@northwind.test']);
}

/** @param class-string<Halogen\Resource<Customer>> $resource */
function customers(string $resource): void
{
    /** @var Halogen\Resource<Customer> $customers */
    $customers = new $resource;
    manages($customers, new OrderResource, new OrderItemResource, new ProductResource, new CategoryResource, new TagResource);
}

/**
 * Customers with one manager.
 *
 * @param  class-string<RelationManager<Customer, *>>  $manager
 * @return class-string<Halogen\Resource<Customer>>
 */
function ordered(string $manager): string
{
    $customers = new class($manager) extends Relations\CustomerResource
    {
        /** @param class-string<RelationManager<Customer, *>> $orders */
        public function __construct(private readonly string $orders) {}

        public function relationManagers(): array
        {
            return [$this->orders];
        }
    };
    manages($customers, new OrderResource, new OrderItemResource, new ProductResource, new CategoryResource, new TagResource);

    return $customers::class;
}

/**
 * @param  class-string<Halogen\Resource<Customer>>  $resource
 * @param  class-string<RelationManager<Customer, *>>  $manager
 */
function related(TestCase $test, string $resource, string $manager): mixed
{
    customers($resource);

    return $test->panel()->resource($resource)->relationManager($manager, buyer())->table()->prop('resource');
}

function buyer(): Customer
{
    return Customer::query()->whereHas('orders.items')->firstOrFail();
}

it('runs an action of the customer over their orders', function () {
    /** @var TestCase $this */
    $customers = ordered(Relations\Header\CustomerOrders::class);
    $customer = buyer();
    $customer->orders()->firstOrFail()->forceFill(['status' => OrderStatus::Pending])->save();

    $table = $this->panel()->resource($customers)->relationManager(Relations\Header\CustomerOrders::class, $customer)->table();
    expect($table->prop('headerActionStates.write-to-the-customer.url'))->toBe("mailto:{$customer->email}");
    $this->panel()->resource($customers)->callAction(Relations\Header\CancelOpenOrders::class, $customer)->assertNotified(Status::Success);
    expect($customer->openOrders()->count())->toBe(0);
});

it('declares what a panel with their owners can serve', function () {
    foreach ([Relations\CustomerResource::class, Relations\Tabs\CustomerResource::class, Relations\Sales\CustomerResource::class] as $customers) {
        customers($customers);
    }
    foreach ([Relations\Shipping\CustomerOrders::class, Relations\Rules\CustomerOrders::class] as $orders) {
        ordered($orders);
    }
    foreach ([Relations\Searched\SupplierProducts::class, Relations\Sold\SupplierProducts::class, Relations\FromTable\SupplierProducts::class, Relations\Terms\SupplierProducts::class] as $products) {
        supplied($products)->delete();
    }
    manages(new Relations\TeammateResource, new Relations\Locked\OrderResource);
    expect(Supplier::query()->exists())->toBeFalse();
});

it('builds the tables that the previews show', function () {
    /** @var TestCase $this */
    $shows = function (string $id, string $resource, string $manager, Customer|Supplier $owner): void {
        /** @var TestCase $this */
        /** @var class-string<\Halogen\Resource<*>> $resource */
        /** @var class-string<RelationManager<*, *>> $manager */
        $scene = decoded(json_decode((string) file_get_contents(scene($id))));
        $shown = decoded($this->panel()->resource($resource)->relationManager($manager, $owner)->table()->prop('resource'));

        expect($shown['table'])->toMatchArray(array_intersect_key($scene['resource']['table'], array_flip(['columns', 'recordActions', 'headerActions'])))
            ->and($shown['form'])->toEqual($scene['resource']['form']);
    };

    $shows('resources/relation-managers/3', ordered(CustomerOrders::class), CustomerOrders::class, buyer());
    $shows('resources/relation-managers/customer-items', ordered(Relations\CustomerItems::class), Relations\CustomerItems::class, buyer());
    $supplier = supplied(Relations\Terms\SupplierProducts::class);
    $shows('resources/managing-relationships/join-row', Relations\SupplierResource::class, Relations\Terms\SupplierProducts::class, $supplier);
    $supplier = supplied(Relations\Files\SupplierProducts::class);
    $scene = decoded(json_decode((string) file_get_contents(scene('resources/managing-relationships/files'))));
    expect(decoded($this->panel()->resource(Relations\SupplierResource::class)->relationManager(Relations\Files\SupplierProducts::class, $supplier)->table()->prop('resource.form')))->toEqual($scene['form']);
    $supplier = supplied(Relations\SupplierProducts::class);
    $shows('resources/relation-managers/5', Relations\SupplierResource::class, Relations\SupplierProducts::class, $supplier);
});

it('places the orders and the items as the page says', function () {
    /** @var TestCase $this */
    customers(Relations\Tabs\CustomerResource::class);
    $customer = buyer();
    $customers = $this->panel()->resource(Relations\Tabs\CustomerResource::class);

    $edit = $customers->edit($customer)->assertProp('relationManagersCombined', true);
    expect(array_column(decoded($edit->prop('relationManagers')), 'label'))->toBe(['Purchases'])->and($edit->prop('relationManager:orders'))->not->toBeNull();
    expect(array_column(decoded($customers->show($customer)->prop('relationManagers')), 'label'))->toBe(['Purchases', 'Items']);

    customers(Relations\Sales\CustomerResource::class);
    $tabs = decoded($this->panel()->resource(Relations\Sales\CustomerResource::class)->edit($customer)->prop('relationManagers'));
    expect(array_column($tabs, 'label'))->toBe(['Sales'])->and(array_column(data_get($tabs, '0.managers'), 'name'))->toBe(['orders', 'items']);
});

it('files a new order under the user who added it', function () {
    /** @var TestCase $this */
    customers(Relations\Tabs\CustomerResource::class);
    $orders = $this->panel()->resource(Relations\Tabs\CustomerResource::class)->relationManager(Relations\Tabs\CustomerOrders::class, $customer = buyer());

    expect($orders->table()->prop('resource.table.headerActions.0'))->toMatchArray(['name' => 'create', 'slideOver' => true, 'modalWidth' => 'lg']);
    $orders->store(['number' => 'P-1', 'total' => '20.00', 'shipping_country' => 'France', 'placed_at' => '2026-12-01T10:00:00Z'])->assertSaved();
    $order = Order::query()->where('number', 'P-1')->firstOrFail();
    expect([$order->customer_id, $order->user_id])->toBe([$customer->id, member(Role::Admin)->id]);

    $customer->forceFill(['deleted_at' => now()])->save();
    $page = "/admin/customers/{$customer->id}/relations/orders/{$order->number}";
    $this->get($page)->assertOk();
    ServesPanel::signIn(Role::Staff);
    $this->get($page)->assertNotFound();
});

it('attaches a product with its terms, once', function () {
    /** @var TestCase $this */
    $supplier = supplied(Relations\Terms\SupplierProducts::class);
    $product = Product::query()->firstOrFail();
    $products = $this->panel()->resource(Relations\SupplierResource::class)->relationManager(Relations\Terms\SupplierProducts::class, $supplier);

    $products->attach([$product], ['preferred' => true, 'lead_time_days' => 5])->assertSaved();
    $products->table()->assertTableColumnState('preferred', true, $product)->assertTableColumnState('lead_time_days', 5, $product);
    $products->attach([$product])->assertInvalid('records');
    $products->update($product, ['name' => $product->name, 'join_row' => ['preferred' => false, 'lead_time_days' => 9]])->assertSaved();
    expect($supplier->products()->firstOrFail()->pivot->lead_time_days)->toBe(9);
});

it('offers the products that the page says', function () {
    /** @var TestCase $this */
    $draft = Product::query()->where('status', '!=', ProductStatus::Active)->firstOrFail();
    $supplier = supplied(Relations\Searched\SupplierProducts::class);
    $this->panel()->resource(Relations\SupplierResource::class)->relationManager(Relations\Searched\SupplierProducts::class, $supplier)
        ->linkable(AttachAction::class, $draft->sku)->assertJsonPath('0.value', (string) $draft->id);

    supplied(Relations\Sold\SupplierProducts::class);
    $this->panel()->resource(Relations\SupplierResource::class)->relationManager(Relations\Sold\SupplierProducts::class, $supplier)
        ->attach([$draft])->assertInvalid('records');

    supplied(Relations\FromTable\SupplierProducts::class);
    $table = $this->panel()->resource(Relations\SupplierResource::class)->relationManager(Relations\FromTable\SupplierProducts::class, $supplier)->table();
    expect($table->prop('resource.table.headerActions.0.modalWidth'))->toBe('4xl');
});

it('moves an order to the teammate who took it, and a note to its supplier', function () {
    /** @var TestCase $this */
    manages(new Relations\TeammateResource, new Relations\Locked\OrderResource);
    $teammate = Teammate::query()->findOrFail(member(Role::Staff)->id);
    [$open, $delivered] = [Order::query()->where('status', OrderStatus::Pending)->firstOrFail(), Order::query()->where('status', OrderStatus::Delivered)->firstOrFail()];
    Order::query()->toBase()->update(['user_id' => null]);
    $orders = $this->panel()->resource(Relations\TeammateResource::class)->relationManager(Relations\TeammatePhoneOrders::class, $teammate);

    $orders->associate([$open])->assertSaved();
    expect($open->refresh()->user_id)->toBe($teammate->id);
    $orders->callAction(DissociateAction::class, $open)->assertSaved();
    $orders->associate([$delivered]);
    expect([$open->refresh()->user_id, $delivered->refresh()->user_id])->toBe([null, null]);

    $supplier = supplied(Relations\SupplierNotes::class);
    $note = Note::query()->forceCreate(['body' => 'Call before noon.']);
    $notes = $this->panel()->resource(Relations\SupplierResource::class)->relationManager(Relations\SupplierNotes::class, $supplier);
    $notes->associate([$note])->assertSaved();
    expect($note->refresh()->notable?->is($supplier))->toBeTrue();
    $notes->callAction(DissociateAction::class, $note)->assertSaved();
    expect($note->refresh()->only('notable_id', 'notable_type'))->toBe(['notable_id' => null, 'notable_type' => null]);
});

it('ships an order from its customer, and keeps a large one for an admin', function () {
    /** @var TestCase $this */
    $customer = Customer::query()->whereRelation('orders', 'status', OrderStatus::Pending)->firstOrFail();
    $order = $customer->orders()->where('status', OrderStatus::Pending)->firstOrFail();
    $customers = ordered(Relations\Shipping\CustomerOrders::class);
    $this->panel()->resource($customers)->relationManager(Relations\Shipping\CustomerOrders::class, $customer)
        ->callAction(MarkAsShipped::class, $order)->assertNotified(Status::Success);
    expect($order->refresh()->status)->toBe(OrderStatus::Shipped);

    $customers = ordered(Relations\Rules\CustomerOrders::class);
    $values = ['number' => $order->number, 'total' => '1500.00'];
    $orders = $this->panel()->resource($customers)->relationManager(Relations\Rules\CustomerOrders::class, $customer);
    $orders->update($order, ['number' => 'TEST', 'total' => '10.00'])->assertInvalid('number');
    $orders->update($order, $values)->assertSaved();
    ServesPanel::signIn(Role::Staff);
    $orders->update($order, $values)->assertInvalid(['total' => 'Only an admin may add an order over $1,000.']);
});

it('writes a tag of a product through the buttons of its manager', function () {
    /** @var TestCase $this */
    $products = new class extends ManagedProducts
    {
        public function recordSubNavigation(): array
        {
            return [];
        }

        public function relationManagers(): array
        {
            return [ProductTags::class];
        }
    };
    manages($products, new CategoryResource, new TagResource);
    $product = Product::query()->firstOrFail();
    $tags = $this->panel()->resource($products::class)->relationManager(ProductTags::class, $product);

    $tags->store(['name' => 'Gift Idea'])->assertSaved();
    $tag = $product->tags()->where('name', 'Gift Idea')->firstOrFail();
    expect($tag->slug)->toBe('gift-idea');
    $tags->update($tag, ['name' => 'Present'])->assertSaved();
    expect($tag->refresh()->only('name', 'slug'))->toBe(['name' => 'Present', 'slug' => 'gift-idea']);
    $tags->callAction(DetachAction::class, $tag)->assertSaved();
    expect($product->tags()->whereKey($tag)->exists())->toBeFalse();
});

it('adds an item to the order that the form names', function () {
    /** @var TestCase $this */
    $customers = ordered(Relations\Added\CustomerItems::class);
    $order = buyer()->orders()->firstOrFail();
    $before = $order->items()->count();

    $this->panel()->resource($customers)->relationManager(Relations\Added\CustomerItems::class, buyer())
        ->store(['order_id' => $order->id, 'product_id' => Product::query()->firstOrFail()->id, 'quantity' => 2, 'unit_price' => '3'])->assertSaved();
    expect($order->items()->count())->toBe($before + 1);
});
