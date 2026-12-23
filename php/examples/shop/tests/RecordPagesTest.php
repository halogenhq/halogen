<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Mail\OrderToShip;
use App\Models\Order;
use App\Models\Product;
use Docs\Labels\OrderLinks;
use Docs\Labels\WarehouseLinks;
use Docs\Pages;
use Docs\Policies\Reuse\ClearNotes;
use Halogen\Action\NoInput;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\Status;
use Illuminate\Support\Facades\Gate;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;

// The samples of the View and Edit pages, and of the links to an action.

it('opens a shipped order for reading, and for editing to an admin alone', function () {
    /** @var TestCase $this */
    ServesPanel::serve(ServesPanel::panel()->resources([Pages\Reading\OrderResource::class]));
    Gate::policy(Order::class, Pages\Reading\OrderPolicy::class);
    $order = Order::query()->where('status', OrderStatus::Shipped)->firstOrFail();
    $orders = $this->panel()->resource(Pages\Reading\OrderResource::class);

    actingAs(member(Role::Staff));
    expect($orders->show($order)->prop('actionStates'))->toBe([]);
    $orders->edit($order)->assertForbidden();

    ServesPanel::signIn(Role::Admin);
    $orders->edit($order)->assertProp('record.number', $order->number);
});

it('shows a packer the order, with the packing slip above it', function () {
    /** @var TestCase $this */
    actingAs(member(Role::Staff));
    $order = Order::query()->has('items')->firstOrFail();
    ServesPanel::serve(ServesPanel::panel()->resources([Pages\Packing\OrderResource::class]));
    /** @var array{resource: array{infolist: mixed}} $scene */
    $scene = decoded(json_decode((string) file_get_contents(scene('resources/pages/view-page-1'))));
    $shown = $this->panel()->resource(Pages\Packing\OrderResource::class)->show($order);
    expect(decoded($shown->prop('resource.infolist')))->toEqual($scene['resource']['infolist']);

    ServesPanel::serve(ServesPanel::panel()->resources([Pages\PackingSlip\OrderResource::class]));
    $this->panel()->resource(Pages\PackingSlip\OrderResource::class)->show($order)
        ->assertProp('headerActions.0.label', 'Packing slip');
});

it('locks a delivered order', function () {
    /** @var TestCase $this */
    ServesPanel::serve(ServesPanel::panel()->resources([Pages\Locked\OrderResource::class]));
    actingAs(member(Role::Admin));
    $order = Order::query()->where('status', OrderStatus::Delivered)->firstOrFail();
    $reason = "This order was delivered, so it can't change.";
    $orders = $this->panel()->resource(Pages\Locked\OrderResource::class);

    $page = $orders->edit($order);
    /** @var array{resource: array{form: mixed}} $scene */
    $scene = decoded(json_decode((string) file_get_contents(scene('resources/pages/edit-page-6'))));
    expect(decoded($page->prop('resource.form')))->toEqual($scene['resource']['form']);
    $orders->update($order, ['shipping_country' => 'France', 'notes' => ''])->assertNotified(Status::Danger, $reason);
    expect($order->refresh()->shipping_country)->not->toBe('France');
});

it('saves the price and the stock without the description', function () {
    ServesPanel::serve(ServesPanel::panel()->resources([Pages\OneSection\ProductResource::class]));
    actingAs(member(Role::Admin));
    $product = Product::query()->firstOrFail();

    from("/admin/products/{$product->slug}/edit")->patch("/admin/products/{$product->slug}?_section=1", ['price' => '12.50', 'stock' => 3]);
    expect($product->refresh()->only('price', 'stock'))->toBe(['price' => '12.50', 'stock' => 3]);
});

it('empties the notes for whoever may edit the order', function () {
    $order = Order::query()->firstOrFail();
    $order->forceFill(['notes' => 'Ring twice.'])->save();
    app(ClearNotes::class)->handle($order, new NoInput);

    expect($order->refresh()->notes)->toBeNull()->and((new ClearNotes)->ability())->toBe('update');
});

it('links an email to the shipping action', function () {
    actingAs(member(Role::Staff));
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();

    expect((string) (new OrderToShip($order))->content()->htmlString)->toContain(e(url("/admin/orders?action=mark-as-shipped&record={$order->number}")));
    get("/admin/orders/{$order->number}/action-modal?action=mark-as-shipped")->assertOk();
});

it('links to the pages of an order', function () {
    actingAs(member(Role::Staff))->get('/admin/orders');
    $order = Order::query()->firstOrFail();

    expect((new OrderLinks)->to($order))->toBe([
        'list' => url('/admin/orders'),
        'pending' => url('/admin/orders?'.http_build_query(['filter' => ['status' => 'pending']])),
        'create' => url('/admin/orders/create'),
        'view' => url("/admin/orders/{$order->number}"),
        'edit' => url("/admin/orders/{$order->number}/edit"),
    ]);
});

it('links to an order in the panel of the warehouse', function () {
    ServesPanel::serve(Panel::make('warehouse')->path('warehouse')->renderer(React::class)->accessFor('view-panel')->resources([Pages\Reading\OrderResource::class]));
    $order = Order::query()->firstOrFail();

    expect((new WarehouseLinks)->to($order))->toBe([
        'list' => url('/warehouse/orders'),
        'create' => url('/warehouse/orders/create'),
        'view' => url("/warehouse/orders/{$order->number}"),
        'edit' => url("/warehouse/orders/{$order->number}/edit"),
    ]);
});
