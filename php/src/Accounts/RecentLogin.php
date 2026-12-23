<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Panels;
use Illuminate\Auth\Events\Login;
use Illuminate\Auth\SessionGuard;
use Illuminate\Contracts\Auth\Factory;
use Illuminate\Http\Request;

/**
 * A user without a password has nothing to confirm with but their login. A "remember me" cookie proves nothing lately.
 *
 * @internal
 */
final readonly class RecentLogin
{
    public function __construct(private Panels $panels, private Factory $auth, private Request $request) {}

    public function handle(Login $event): void
    {
        if (! $this->request->hasSession() || ! array_any($this->panels->all(), fn ($panel): bool => $panel->guard === $event->guard)) {
            return;
        }
        $guard = $this->auth->guard($event->guard);
        if ((string) $event->user->getAuthPassword() === '' && $guard instanceof SessionGuard && ! $guard->viaRemember()) {
            PasswordConfirmation::confirmUser($this->request, $event->guard, $event->user->getAuthIdentifier());
        }
    }
}
