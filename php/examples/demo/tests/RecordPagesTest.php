<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\User;
use Inertia\Testing\AssertableInertia;

use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;

it('keeps a colleague\'s contact details without the rest of their profile', function () {
    actAs(Role::Editor);
    $author = User::query()->where('role', Role::Author)->firstOrFail();

    patchJson("/admin/forge/staff/{$author->id}/contact-details", ['email' => 'moved@example.com', 'timezone' => 'Asia/Tokyo', 'role' => 'admin'])->assertRedirect();
    expect($author->refresh()->only(['email', 'timezone', 'role']))->toBe(['email' => 'moved@example.com', 'timezone' => 'Asia/Tokyo', 'role' => Role::Author]);
});

it('shows an editor why they can\'t change an admin\'s', function () {
    actAs(Role::Editor);
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();

    get("/admin/forge/staff/{$admin->id}/contact-details")->assertOk()->assertInertia(fn (AssertableInertia $page) => $page->where('page.submitDenial', 'Only admins edit another admin'));
    patchJson("/admin/forge/staff/{$admin->id}/contact-details", ['email' => 'moved@example.com'])->assertForbidden();
});

it('shows an admin alone what a role gives a colleague', function () {
    actAs(Role::Admin);
    $author = User::query()->where('role', Role::Author)->firstOrFail();
    $path = "/admin/forge/staff/{$author->id}/access";

    expect(get($path)->assertOk()->inertiaProps('record.abilities'))->toMatchArray([
        'The Forge · Gate::view_panel' => 'Allowed',
        'The Forge · Gate::view_activity' => 'Denied',
        'The Forge · Gate::export_activity' => 'Denied',
        'posts · PostPolicy::create' => 'Allowed',
        'posts · PostPolicy::update' => 'Depends on the record',
        'staff · UserPolicy::view_access' => 'Depends on the record',
        'staff · UserPolicy::assign_role' => 'Denied',
        'Settings · Gate::update_settings' => 'Denied',
    ]);
    actAs(Role::Editor);
    get($path)->assertForbidden();
});
