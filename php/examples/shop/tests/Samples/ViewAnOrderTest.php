<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/7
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
// #endregion test-and-deploy/test-resources/7
