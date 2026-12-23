<?php

declare(strict_types=1);

// #region resources/lifecycle-hooks/stale-saves-4
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Illuminate\Support\Facades\Session;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('writes nothing when another save came first', function () {
    /** @var TestCase $this */
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $sam = User::query()->where('role', Role::Staff)->firstOrFail();
    $order = Order::query()->firstOrFail();
    $orders = $this->panel()->resource(OrderResource::class);

    actingAs($sam);
    /** @var array<string, mixed> $opened */
    $opened = $orders->edit($order)->prop('record');

    Session::flush();
    actingAs($olivia);
    $orders->update($order, [...$opened, 'notes' => 'Gift wrap'])->assertSaved();

    Session::flush();
    actingAs($sam);
    $orders->update($order, [...$opened, 'notes' => 'Leave at the door'])
        ->assertInertiaFlash('conflict.theirs.notes', 'Gift wrap');

    expect($order->refresh()->notes)->toBe('Gift wrap');
});
// #endregion resources/lifecycle-hooks/stale-saves-4
