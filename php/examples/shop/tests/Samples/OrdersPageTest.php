<?php

declare(strict_types=1);

// #region test-and-deploy/set-up-tests/1
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('opens the orders for the team', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    $this->panel()->resource(OrderResource::class)
        ->index()
        ->assertProp('resource.slug', 'orders')
        ->assertTableColumnExists('number');
});
// #endregion test-and-deploy/set-up-tests/1
