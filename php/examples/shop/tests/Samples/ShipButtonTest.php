<?php

declare(strict_types=1);

// #region test-and-deploy/test-actions/2
use App\Admin\Actions\MarkAsShipped;
use App\Admin\Actions\MarkSelectedAsShipped;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\Action\DeleteAction;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('offers to ship only an open order', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $pending = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $delivered = Order::query()->where('status', OrderStatus::Delivered)->firstOrFail();
    $orders = $this->panel()->resource(OrderResource::class);

    $orders->search($pending->number)->index()
        ->assertRecordActionVisible(MarkAsShipped::class, $pending)
        ->assertRecordActionHidden(DeleteAction::class, $pending)
        ->assertBulkActionVisible(MarkSelectedAsShipped::class);
    $orders->search($delivered->number)->index()
        ->assertRecordActionHidden(MarkAsShipped::class, $delivered);
});
// #endregion test-and-deploy/test-actions/2
