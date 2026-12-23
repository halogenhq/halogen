<?php

declare(strict_types=1);

use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\Product;
use Docs\HowItWorks\OrderResource as OrderResourceOfPage;
use Docs\HowItWorks\RestockCancelledOrder;
use Halogen\Action\DeleteAction;
use Halogen\Events\RecordUpdated;
use Halogen\Schema\Status;
use Illuminate\Support\Facades\Event;
use Tests\ServesPanel;
use Tests\TestCase;

it('keeps an order that has shipped', function () {
    /** @var TestCase $this */
    app()->bind(OrderResource::class, OrderResourceOfPage::class);
    ServesPanel::signIn(Role::Admin);
    $orders = $this->panel()->resource(OrderResource::class);
    $shipped = Order::query()->where('status', OrderStatus::Shipped)->firstOrFail();

    $orders->callAction(DeleteAction::class, $shipped)
        ->assertNotified(Status::Danger, "Order #{$shipped->number} has shipped. Cancel it instead.");
    expect($shipped->fresh())->not->toBeNull();
});

it('puts the items of a cancelled order back on the shelf', function () {
    /** @var TestCase $this */
    Event::listen(RecordUpdated::class, RestockCancelledOrder::class);
    ServesPanel::signIn(Role::Staff);
    $order = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $item = $order->items()->firstOrFail();
    $product = Product::query()->findOrFail($item->product_id);
    $stock = $product->stock;
    $orders = $this->panel()->resource(OrderResource::class);
    /** @var array<string, mixed> $input */
    $input = $orders->edit($order)->prop('record');

    $orders->update($order, [...$input, 'notes' => 'Call first'])->assertSaved();
    expect($product->refresh()->stock)->toBe($stock);

    $input = [...$input, 'notes' => 'Call first', 'status' => 'cancelled'];
    unset($input['version']);
    $orders->update($order, $input)->assertSaved();
    expect($order->refresh()->status)->toBe(OrderStatus::Cancelled)
        ->and($product->refresh()->stock)->toBe($stock + $item->quantity);
});
