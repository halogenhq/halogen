<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region test-and-deploy/test-actions/accounts-1
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('shows the orders to staff with a second factor', function () {
    /** @var TestCase $this */
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $staff->forceFill(['has_email_authentication' => true])->save();
    actingAs($staff);

    $this->withSecondFactorPassed($staff)->panel()->resource(OrderResource::class)->index()
        ->assertTableColumnExists('number');
});
// #endregion test-and-deploy/test-actions/accounts-1

beforeEach(fn () => SecondFactors::serve());
