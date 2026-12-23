<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Events\AuthorizationDenied;
use Halogen\PanelDefinition;
use Halogen\Support\Dispatch;
use Illuminate\Auth\Events\Attempting;
use Illuminate\Auth\Events\Failed;
use Illuminate\Auth\Events\Validated;
use Illuminate\Auth\SessionGuard;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Auth\Factory;
use Illuminate\Contracts\Auth\UserProvider;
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

    /** The user whose password it is, whom nothing logs in yet. One whom the panel refuses fails as a wrong password does. */
    public function check(string $login, #[SensitiveParameter] string $password, bool $isRemembered): ?Authenticatable
    {
        return $this->attempt([$this->panel->accounts->loginField => $login, 'password' => $password], $isRemembered, function (UserProvider $users, array $credentials, ?Authenticatable &$user): ?Authenticatable {
            $user = $users->retrieveByCredentials($credentials);
            if ($user === null || ! $users->validateCredentials($user, $credentials) || ! $this->admits($user)) {
                return null;
            }
            event(new Validated($this->panel->guard, $user));
            if (config()->boolean('hashing.rehash_on_login', true)) {
                $users->rehashPasswordIfRequired($user, $credentials);
            }

            return $user;
        });
    }

    /** @param Closure(UserProvider): ?Authenticatable $find The user whose passkey answered, or whose account elsewhere did. */
    public function checkFound(Closure $find, bool $isRemembered): ?Authenticatable
    {
        return $this->attempt([], $isRemembered, function (UserProvider $users, array $credentials, ?Authenticatable &$user) use ($find): ?Authenticatable {
            $user = $find($users);

            return $user !== null && $this->admits($user) ? $user : null;
        });
    }

    /**
     * @param  array<string, string>  $credentials
     * @param  Closure(UserProvider, array<string, string>, ?Authenticatable): ?Authenticatable  $check  Sets its last argument to the user that it found.
     */
    private function attempt(#[SensitiveParameter] array $credentials, bool $isRemembered, Closure $check): ?Authenticatable
    {
        return $this->timebox->call(function () use ($credentials, $isRemembered, $check): ?Authenticatable {
            event(new Attempting($this->panel->guard, $credentials, $isRemembered));
            $found = null;
            $user = $check($this->guard()->getProvider(), $credentials, $found);
            if ($user === null) {
                event(new Failed($this->panel->guard, $found, $credentials));
            }

            return $user;
        }, self::LOGIN_MICROSECONDS);
    }

    // The page tells a refusal and a wrong password alike, so only the event tells them apart.
    private function admits(Authenticatable $user): bool
    {
        $admits = $this->access->admits($user);
        if (! $admits) {
            Dispatch::event(AuthorizationDenied::of($this->panel, $user, request()));
        }

        return $admits;
    }
}
