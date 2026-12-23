<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/8
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('starts an order with the customer of the link', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customer = Customer::query()->firstOrFail();

    $this->panel()->get("orders/create?fill[customer_id]={$customer->id}")
        ->assertProp('optionLabels.customer_id', $customer->name);
});
// #endregion test-and-deploy/test-resources/8
