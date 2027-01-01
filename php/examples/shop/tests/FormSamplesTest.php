<?php

declare(strict_types=1);

use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use App\Policies\OrderPolicy;
use Docs\Authorization;
use Docs\Forms;
use Docs\Policies;
use Halogen\Action\Action;
use Halogen\Action\BoundActions;
use Halogen\Action\FormAction;
use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Http\ActionSchema;
use Halogen\Resource;
use Halogen\Schema\Status;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Gate;
use Tests\SampleResource;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

// The samples of docs/app that the pages of the forms show.

/**
 * Serves the sample in place of Shop's own resource of the model.
 *
 * @param  \Halogen\Resource<*>  $sample
 */
function serves(string $own, Resource $sample): void
{
    app()->bind($own, fn (): Resource => $sample);
}

beforeEach(fn () => Gate::policy(Order::class, Policies\OrderPolicy::class));

it('declares what a panel can serve', function (string $class) {
    /** @var Halogen\Resource<Order> $resource */
    $resource = app()->make($class);
    app(Declarations::class)->checkWithSchema([$resource, new CustomerResource]);

    expect($resource->model())->toBe(Order::class);
})->with([
    Authorization\Cancelling\OrderResource::class,
    Authorization\Shipment\OrderResource::class,
    Forms\Live\OrderResource::class,
    Forms\Locked\OrderResource::class,
    Forms\Totals\OrderResource::class,
]);

it('asks for the code that the preview shows', function (string $action, string $id) {
    /** @var class-string<Action<Customer, Forms\ConfirmPhoneInput>> $action */
    actingAs(member(Role::Admin))->get('/admin/customers');
    $bound = BoundActions::of([$action], Customer::class, app())->all()[0];
    /** @var array{form: mixed} $scene */
    $scene = decoded(json_decode((string) file_get_contents(scene($id))));

    expect($bound->problems())->toBe([])
        ->and(decoded($bound->form?->toSchema(app(ActionSchema::class)->form(new CustomerResource, $bound->fields, null))))->toEqual($scene['form']);
})->with([
    [Forms\ConfirmPhone::class, 'forms/text-input/one-time-code-input-1'],
    [Forms\Long\ConfirmPhone::class, 'forms/text-input/one-time-code-input-2'],
]);

it('submits a complete code', function () {
    $field = BoundActions::of([Forms\Submitting\ConfirmPhone::class], Customer::class, app())->all()[0]->fields[0];

    expect(decoded($field->toSchema()))->toHaveKey('submitOnCompletion', true);
});

it('confirms the phone number of the code that the shop sent', function () {
    $customer = Customer::query()->firstOrFail();
    Cache::put("phone-code.{$customer->id}", '047219');
    $action = new Forms\ConfirmPhone;

    expect(fn () => $action->handle($customer, new Forms\ConfirmPhoneInput('047218')))->toThrow('This isn\'t the code that we sent.')
        ->and($action->handle($customer, new Forms\ConfirmPhoneInput('047219'))->notification?->toSchema()->title)->toBe('Phone number confirmed.')
        ->and(Cache::has("phone-code.{$customer->id}"))->toBeFalse();
});

it('fills the country of the customer', function () {
    $order = new Columns(Order::class);
    serves(OrderResource::class, new SampleResource(Form::make([
        Select::relationship($order->customer->name)->required(),
        TextInput::make($order->shipping_country)->required()->suffixAction(Forms\UseCustomerCountry::class),
    ])));
    $customer = Customer::query()->firstOrFail();
    actingAs(member(Role::Staff));

    postJson('/admin/orders/form-actions/use-customer-country', ['action' => 'create', 'state' => ['customer_id' => (string) $customer->id]])
        ->assertOk()->assertJsonPath('state.shipping_country', $customer->country);
    postJson('/admin/orders/form-actions/use-customer-country', ['action' => 'create', 'state' => (object) []])
        ->assertUnprocessable()->assertJsonPath('message', 'Choose the customer first.');
});

it('capitalizes a SKU', function (string $action) {
    /** @var class-string<FormAction<Product>> $action */
    $product = new Columns(Product::class);
    serves(ProductResource::class, new SampleResource(Form::make([TextInput::make($product->sku)->required()->prefixAction($action)])));
    actingAs(member(Role::Admin));

    postJson('/admin/products/form-actions/normalize-sku', ['action' => 'create', 'state' => ['sku' => 'aud-1001']])
        ->assertOk()->assertJsonPath('state.sku', 'AUD-1001');

    session()->flush();
    actingAs(member(Role::Staff));
    postJson('/admin/products/form-actions/normalize-sku', ['action' => 'create', 'state' => ['sku' => 'aud-1001']])->assertForbidden();
})->with([Forms\NormalizeSku::class, Forms\Availability\NormalizeSku::class]);

it('asks for the password before it capitalizes a SKU', function () {
    $product = new Columns(Product::class);
    serves(ProductResource::class, new SampleResource(Form::make([TextInput::make($product->sku)->required()->prefixAction(Forms\Password\NormalizeSku::class)])));
    actingAs(member(Role::Admin));
    $run = fn () => postJson('/admin/products/form-actions/normalize-sku', ['action' => 'create', 'state' => ['sku' => 'aud-1001']]);

    $run()->assertStatus(423);
    post('/admin/confirm-password', ['password' => 'password']);
    $run()->assertOk()->assertJsonPath('state.sku', 'AUD-1001');
});

it('starts a UPS tracking number, and ships the order', function () {
    /** @var TestCase $this */
    $own = new /** @extends resource<Order> */ class extends Resource
    {
        protected string $model = Order::class;

        public function form(Columns $order): Form
        {
            return Form::make([TextInput::make($order->number)->required()]);
        }

        public function table(Columns $order): Table
        {
            return Table::make([TextColumn::make($order->number)])->recordActions([Forms\ShipWithCarrier::class]);
        }
    };
    serves(OrderResource::class, $own);
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    actingAs(member(Role::Staff));

    postJson("/admin/orders/{$order->number}/actions/ship-with-carrier/form-state", ['field' => 'carrier', 'state' => ['carrier' => 'ups']])
        ->assertOk()->assertJsonPath('state.tracking_number', '1Z');
    $this->panel()->resource(OrderResource::class)
        ->callAction(Forms\ShipWithCarrier::class, $order, ['carrier' => 'ups', 'tracking_number' => '1Z999'])
        ->assertNotified(Status::Success, "Order #{$order->number} shipped.");

    expect($order->refresh()->status)->toBe(OrderStatus::Shipped);
});

it('keeps a delivered order as it is', function () {
    /** @var TestCase $this */
    serves(OrderResource::class, new Forms\Locked\OrderResource);
    Gate::policy(Order::class, OrderPolicy::class);
    $order = Order::query()->where('status', OrderStatus::Delivered)->firstOrFail();
    actingAs(member(Role::Staff));
    $orders = $this->panel()->resource(OrderResource::class);

    $orders->edit($order)->assertProp('resource.form.locked', true);
    $orders->update($order, ['number' => '1', 'status' => 'pending']);
    expect($order->refresh()->status)->toBe(OrderStatus::Delivered);
});

it('shows the total and the shipment to an admin alone', function (Resource $sample, string $field) {
    /** @var TestCase $this */
    serves(OrderResource::class, $sample);
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    actingAs(member(Role::Admin));
    $this->panel()->resource(OrderResource::class)->edit($order)->assertFormFieldExists($field);
    session()->flush();
    actingAs(member(Role::Staff));
    $this->panel()->resource(OrderResource::class)->edit($order)->assertFormFieldDoesNotExist($field);
})->with([[new Forms\Totals\OrderResource, 'total'], [new Authorization\Shipment\OrderResource, 'shipped_at']]);

it('lets an admin alone cancel an order', function () {
    /** @var TestCase $this */
    serves(OrderResource::class, new Authorization\Cancelling\OrderResource);
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    actingAs(member(Role::Staff));
    $this->panel()->resource(OrderResource::class)->update($order, ['status' => 'cancelled'])->assertInvalid(['status' => 'The selected status is invalid.']);
    session()->flush();
    actingAs(member(Role::Admin));
    $this->panel()->resource(OrderResource::class)->update($order, ['status' => 'cancelled'])->assertSaved();
});

it('adds up the lines of an order as they are typed', function () {
    /** @var array<string, Form> $samples */
    $samples = require dirname(__DIR__).'/docs/forms/repeater.php';
    serves(OrderResource::class, new SampleResource($samples['forms/expressions/running-total']));
    $lines = [['product_id' => 1, 'quantity' => 3, 'unit_price' => '19.90'], ['product_id' => null, 'quantity' => null, 'unit_price' => null], ['product_id' => 2, 'quantity' => '2', 'unit_price' => 0.1]];

    actingAs(member(Role::Staff))->postJson('/admin/orders/form-state', ['action' => 'create', 'field' => 'items', 'state' => ['items' => $lines, 'total' => '1.00']])
        ->assertOk()
        ->assertExactJson(['state' => ['total' => '59.90']]);
});

it("gives a customer's country to the addresses without one", function () {
    /** @var array<string, Form> $samples */
    $samples = require dirname(__DIR__).'/docs/forms/repeater.php';
    serves(CustomerResource::class, new SampleResource($samples['forms/expressions/fill-items']));
    $addresses = [['label' => 'Home', 'street' => 'Unter den Linden 1', 'city' => 'Berlin', 'country' => 'Austria'], ['label' => 'Office', 'street' => '', 'city' => '', 'country' => '']];

    actingAs(member(Role::Staff))->postJson('/admin/customers/form-state', ['action' => 'create', 'field' => 'country', 'state' => ['country' => 'Germany', 'addresses' => $addresses]])
        ->assertOk()
        ->assertExactJson(['state' => ['addresses.1.country' => 'Germany']]);
});

it("starts an order at the products of the customer's last one, unless it has one", function () {
    /** @var array<string, Form> $samples */
    $samples = require dirname(__DIR__).'/docs/forms/repeater.php';
    serves(OrderResource::class, new SampleResource($samples['forms/expressions/add-items']));
    $last = Order::query()->latest('placed_at')->firstOrFail();
    $change = fn (array $lines) => actingAs(member(Role::Staff))->postJson('/admin/orders/form-state', ['action' => 'create', 'field' => 'customer_id', 'state' => ['customer_id' => $last->customer_id, 'items' => $lines]])->assertOk();
    $blank = ['product_id' => null, 'quantity' => 1, 'unit_price' => null];

    $filled = $change([$blank])->assertJsonPath('items.items', $last->items->map(fn () => null)->all());
    expect($filled->json('state'))->toMatchArray(['items.0.product_id' => $last->items->firstOrFail()->product_id]);
    $change([$blank, ['product_id' => 1] + $blank])->assertExactJson(['items' => ['items' => [1]]]);
});
