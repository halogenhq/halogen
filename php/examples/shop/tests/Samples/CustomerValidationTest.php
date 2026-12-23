<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/5
use App\Admin\CustomerResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('requires an email address', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customers = $this->panel()->resource(CustomerResource::class);

    $customers->store(['name' => 'Mai Pham', 'country' => 'Vietnam', 'email' => ''])
        ->assertInvalid('email')
        ->assertNotNotified();
    $customers->create()->assertInvalid('email');
});
// #endregion test-and-deploy/test-resources/5
