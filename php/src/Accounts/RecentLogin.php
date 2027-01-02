<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Panels;
use Illuminate\Auth\Events\Login;
use Illuminate\Auth\SessionGuard;
use Illuminate\Contracts\Auth\Factory;
use Illuminate\Http\Request;

/**
 * Notes when the user logged in, on the panel's page or on the host's own. A "remember me" cookie proves nothing lately. The
 * application dispatches the event itself for a guard that isn't the session's.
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
        if ($guard instanceof SessionGuard && $guard->viaRemember()) {
            return;
        }
        PasswordConfirmation::recordLogin($this->request, $event->guard, $event->user->getAuthIdentifier());
        IdleLogin::forgetEnd($this->request);
    }
}
