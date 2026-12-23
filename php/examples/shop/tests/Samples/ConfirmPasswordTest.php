<?php

declare(strict_types=1);

// #region users-and-access/profile/password-confirmation-3
use App\Enums\Role;
use App\Models\User;
use Halogen\Events\PasswordConfirmed;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\post;

it('confirms the logged-in user with their password', function () {
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    Event::fake([PasswordConfirmed::class]);
    actingAs($staff);

    post('/admin/confirm-password', ['password' => 'password'])->assertRedirect('/admin');

    Event::assertDispatched(fn (PasswordConfirmed $event): bool => $event->actor === $staff->id);
});
// #endregion users-and-access/profile/password-confirmation-3
