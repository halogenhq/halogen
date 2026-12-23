<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/exports-and-imports-1
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('exports the pending orders alone', function () {
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $pending = Order::query()->where('status', OrderStatus::Pending)->firstOrFail();
    $shipped = Order::query()->where('status', OrderStatus::Shipped)->firstOrFail();

    $link = post('/admin/orders/exports', ['query' => 'tab=pending', 'columns' => ['number']])
        ->assertRedirect()
        ->headers->get('Location');
    $file = get((string) $link)->assertDownload('orders.csv')->streamedContent();

    expect($file)->toContain("#{$pending->number}");
    expect($file)->not->toContain("#{$shipped->number}");
});
// #endregion test-and-deploy/test-resources/exports-and-imports-1

beforeEach(fn () => servesTransfers('Docs\Exports\OrderResource'));
