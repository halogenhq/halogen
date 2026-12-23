<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Docs\Exports\OrderResource;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

beforeEach(fn () => servesTransfers(OrderResource::class));

// #region test-and-deploy/test-resources/exports-and-imports-1
it('exports the pending orders alone', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    $pending = Order::query()->where('status', OrderStatus::Pending)->pluck('number')->map(fn (string $number): string => "#{$number}");

    $rows = $this->panel()->resource(OrderResource::class)->tab('pending')->exportRows(columns: ['number']);

    expect($rows[0])->toBe(['Number'])
        ->and(array_column(array_slice($rows, 1), 0))->toEqualCanonicalizing($pending->all());
});
// #endregion test-and-deploy/test-resources/exports-and-imports-1
