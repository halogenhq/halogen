<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Events\AuthorizationDenied;
use Halogen\PanelDefinition;
use Illuminate\Auth\SessionGuard;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Auth\Factory;
use Illuminate\Support\Timebox;
use LogicException;
use SensitiveParameter;

/**
 * The guard that the panel's users log in to.
 *
 * @internal
 */
final readonly class PanelGuard
{
    // Longer than a password's hash takes to check, so that a failure's time doesn't tell whether the account exists.
    private const int LOGIN_MICROSECONDS = 500_000;

    public function __construct(private Factory $auth, private PanelAccess $access, private PanelDefinition $panel, private Timebox $timebox) {}

    public function guard(): SessionGuard
    {
        $guard = $this->auth->guard();

        return $guard instanceof SessionGuard
            ? $guard
            : throw new LogicException("The [{$this->panel->id}] panel needs a guard of the `session` driver.");
    }

    /** A user whom the panel refuses fails as a wrong password does. */
    public function login(string $login, #[SensitiveParameter] string $password, bool $remember): bool
    {
        return $this->timebox->call(fn (): bool => $this->guard()->attemptWhen(
            ['email' => $login, 'password' => $password],
            fn (Authenticatable $user): bool => $this->admits($user),
            $remember,
        ), self::LOGIN_MICROSECONDS);
    }

    // The page tells a refusal and a wrong password alike, so only the event tells them apart.
    private function admits(Authenticatable $user): bool
    {
        $admits = $this->access->admits($user);
        if (! $admits) {
            event(AuthorizationDenied::of($this->panel, $user, request()));
        }

        return $admits;
    }
}
