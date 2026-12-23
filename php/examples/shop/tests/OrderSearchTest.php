<?php

declare(strict_types=1);

// #region tables/search/14
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('finds an order by its number', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $wanted = Order::query()->where('number', '10263')->firstOrFail();
    $other = Order::query()->where('number', '10264')->firstOrFail();
    actingAs($staff);

    $this->panel()->resource(OrderResource::class)
        ->search('10263')
        ->index()
        ->assertCanSeeTableRecords($wanted)
        ->assertCanNotSeeTableRecords($other);
});
// #endregion tables/search/14
