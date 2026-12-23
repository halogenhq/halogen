<?php

declare(strict_types=1);

// #region test-and-deploy/set-up-tests/smoke-tests-1
use App\Admin\CustomerResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Illuminate\Support\Str;
use Tests\TestCase;

it('lets an admin keep the customers that staff never delete', function () {
    /** @var TestCase $this */
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $customer = fn (): Customer => Customer::query()->forceCreate(['name' => 'Mai Pham', 'email' => Str::random().'@example.com', 'country' => 'Vietnam']);

    $this->panel()->resource(CustomerResource::class)->assertWorks($admin, $customer, refusing: [$staff]);
});
// #endregion test-and-deploy/set-up-tests/smoke-tests-1
