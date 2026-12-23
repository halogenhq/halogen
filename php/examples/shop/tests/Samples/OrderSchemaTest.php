<?php

declare(strict_types=1);

// #region test-and-deploy/test-resources/authorization-2
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('shows each role its fields, columns and actions', function (Role $role) {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', $role)->firstOrFail());

    $this->panel()->resource(OrderResource::class)->assertSchemaSnapshot($role->value);
})->with([Role::Admin, Role::Staff]);
// #endregion test-and-deploy/test-resources/authorization-2
