<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region test-and-deploy/test-resources/pages-and-widgets-2
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;

it('requires a name for the store', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $this->panel()->get('settings')->assertFormFieldExists('store_name');

    from('/admin/settings')
        ->patch('/admin/settings', ['store_name' => '', 'support_email' => 'help@example.com'])
        ->assertRedirect('/admin/settings');
    $this->panel()->get('settings')->assertInvalid('store_name');
});
// #endregion test-and-deploy/test-resources/pages-and-widgets-2

beforeEach(fn () => Settings::serve());
