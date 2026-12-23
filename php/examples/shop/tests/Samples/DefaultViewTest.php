<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region tables/saved-views/views-test
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

it('opens the list with the default view', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    $this->panel()->resource(OrderResource::class)->tab('pending')
        ->saveView('To pack', isDefault: true)
        ->assertRedirect('/admin/orders');

    get('/admin/orders')->assertRedirect('/admin/orders?tab=pending');
});
// #endregion tables/saved-views/views-test

beforeEach(fn () => KeptLists::serve());
