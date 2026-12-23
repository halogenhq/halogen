<?php

declare(strict_types=1);

// #region users-and-access/index/panel-access-7
use App\Enums\Role;
use App\Models\User;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

it('lets the whole team in', function () {
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();

    actingAs($staff)->get('/admin/orders')->assertOk();
});

it('sends a guest to the login page', function () {
    get('/admin/orders')->assertRedirect('/admin/login');
});
// #endregion users-and-access/index/panel-access-7
