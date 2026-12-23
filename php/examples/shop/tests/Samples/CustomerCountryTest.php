<?php

declare(strict_types=1);

// #region testing/actions-and-accounts/form-action
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\postJson;

it("fills the customer's country", function () {
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customer = Customer::query()->firstOrFail();

    postJson('/admin/orders/form-actions/use-customer-country', [
        'action' => 'create',
        'state' => ['customer_id' => $customer->id],
    ])->assertOk()->assertJsonPath('state.shipping_country', $customer->country);
});
// #endregion testing/actions-and-accounts/form-action

beforeEach(fn () => app()->bind(OrderResource::class, 'Docs\Testing\OrderResource'));
