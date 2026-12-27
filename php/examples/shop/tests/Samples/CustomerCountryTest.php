<?php

declare(strict_types=1);

// #region testing/actions-and-accounts/form-action
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it("fills the customer's country", function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customer = Customer::query()->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->callFormAction('use-customer-country', ['customer_id' => $customer->id])
        ->assertOk()
        ->assertJsonPath('state.shipping_country', $customer->country);
});
// #endregion testing/actions-and-accounts/form-action

beforeEach(fn () => app()->bind(OrderResource::class, 'Docs\Testing\OrderResource'));
