<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region resources/global-search/13
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('finds an order by its customer', function () {
    /** @var TestCase $this */
    $olivia = Customer::query()->has('orders')->firstOrFail();
    $order = $olivia->orders()->firstOrFail();
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    [$customers, $orders] = $this->panel()->globalSearch($olivia->name);

    expect(array_column($customers->results, 'url'))->toContain(url("/admin/customers/{$olivia->id}/edit"))
        ->and(array_column($orders->results, 'url'))->toContain(url("/admin/orders/{$order->number}/edit"));
});
// #endregion resources/global-search/13

beforeEach(fn () => Palette::serve());
