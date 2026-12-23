<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/forms-2
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('finds a customer by name', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customer = Customer::query()->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->options('customer_id', search: $customer->name)
        ->assertOk()
        ->assertExactJson([['value' => (string) $customer->id, 'label' => $customer->name]]);
});
// #endregion test-and-deploy/test-resources/forms-2
