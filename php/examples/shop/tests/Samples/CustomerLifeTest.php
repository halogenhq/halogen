<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/3
use App\Admin\CustomerResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Halogen\Action\DeleteAction;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertModelMissing;

it('adds, renames and deletes a customer', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $customers = $this->panel()->resource(CustomerResource::class);

    $customers->store(['name' => 'Mai Pham', 'email' => 'mai@example.com', 'country' => 'Vietnam', 'discount' => 0])->assertSaved();
    $mai = Customer::query()->where('email', 'mai@example.com')->firstOrFail();

    $opened = $customers->edit($mai)->submitted();
    $customers->update($mai, [...$opened, 'name' => 'Mai Pham Thi'])->assertSaved();
    expect($mai->refresh()->name)->toBe('Mai Pham Thi');

    $customers->callAction(DeleteAction::class, $mai)->assertSaved();
    assertModelMissing($mai);
});
// #endregion test-and-deploy/test-resources/3
