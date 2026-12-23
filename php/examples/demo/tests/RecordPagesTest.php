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

    get("/admin/forge/staff/{$admin->id}/contact-details")->assertOk()->assertInertia(fn (AssertableInertia $page) => $page->where('page.submitDenial', 'Only admins edit another admin.'));
    patchJson("/admin/forge/staff/{$admin->id}/contact-details", ['email' => 'moved@example.com'])->assertForbidden();
});
