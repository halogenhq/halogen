<?php

declare(strict_types=1);

// #region test-and-deploy/set-up-tests/5
use App\Admin\CustomerResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Halogen\Schema\RecordAbility;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('lets only an admin delete a customer', function () {
    /** @var TestCase $this */
    $customer = Customer::query()->firstOrFail();
    $customers = $this->panel()->resource(CustomerResource::class)->search($customer->email);

    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customers->index()
        ->assertCanSeeTableRecords($customer)
        ->assertRecordForbidden(RecordAbility::Delete, $customer);

    session()->flush();
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $customers->index()->assertRecordAllowed(RecordAbility::Delete, $customer);
});
// #endregion test-and-deploy/set-up-tests/5
