<?php

declare(strict_types=1);

// #region test-and-deploy/test-actions/events-and-notifications-2
use App\Enums\Role;
use App\Models\User;
use Illuminate\Auth\Events\Failed;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\postJson;

it('leaves a trail of a wrong password', function () {
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    Event::fake([Failed::class]);

    postJson('/admin/login', ['email' => $staff->email, 'password' => 'wrong'])->assertUnprocessable();

    Event::assertDispatched(fn (Failed $event): bool => $event->credentials['email'] === $staff->email);
});
// #endregion test-and-deploy/test-actions/events-and-notifications-2
