<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\Http\PanelGuard;
use Halogen\PanelDefinition;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\Request;

/**
 * What the browser's session holds of a second step: a login whose password passed, and the user whose challenge did.
 *
 * @internal
 */
#[Scoped]
final readonly class SecondFactorSession
{
    private const string PENDING = 'halogen.multi_factor';

    private const string PASSED = 'halogen.multi_factor_passed';

    private const string FAILED = 'halogen.multi_factor_failed';

    private const string PREPARED = 'halogen.multi_factor_prepared';

    private const int PENDING_SECONDS = 600;

    public function __construct(private PanelDefinition $panel, private PanelGuard $guard) {}

    /**
     * What a ceremony or a code in the cache belongs to. The session's token changes with each login as its ID does, and a test
     * that sends no cookie keeps it.
     */
    public static function name(Request $request): string
    {
        return hash('sha256', $request->session()->token());
    }

    /** Keeps a login whose password passed until its second factor does. The user isn't logged in. */
    public function begin(Request $request, Authenticatable $user, bool $isRemembered): void
    {
        $this->forget($request);
        $this->forgetPassed($request);
        // A session that someone planted in the browser never holds a login under way.
        $request->session()->regenerate(destroy: true);
        $request->session()->put(self::PENDING, [
            'panel' => $this->panel->id,
            'user' => $user->getAuthIdentifier(),
            'password' => $this->guard->guard()->hashPasswordForCookie($user->getAuthPassword()),
            'remember' => $isRemembered,
            'until' => now()->getTimestamp() + self::PENDING_SECONDS,
        ]);
    }

    public function hasPending(Request $request): bool
    {
        return $request->session()->has(self::PENDING);
    }

    /** The login under way, or null once it's over: after ten minutes, and when the account's password changed since. */
    public function pending(Request $request): ?PendingLogin
    {
        $held = $request->session()->get(self::PENDING);
        if (! is_array($held) || ($held['panel'] ?? null) !== $this->panel->id || ! is_int($held['until'] ?? null) || now()->getTimestamp() >= $held['until']) {
            return null;
        }
        $user = $this->guard->guard()->getProvider()->retrieveById($held['user'] ?? null);
        $password = $held['password'] ?? null;

        return $user !== null && is_string($password) && hash_equals($password, $this->guard->guard()->hashPasswordForCookie($user->getAuthPassword()))
            ? new PendingLogin($user, ($held['remember'] ?? null) === true)
            : null;
    }

    /** Records that this browser passed the user's challenge, for as long as its session lasts. */
    public function pass(Request $request, Authenticatable $user): void
    {
        $this->forget($request);
        $passed = $request->session()->get(self::PASSED);
        $request->session()->put(self::PASSED, [...(is_array($passed) ? $passed : []), $this->panel->guard => self::user($user)]);
    }

    /** @return array<string, array<string, string>> What a session holds of a user who passed, for a test that acts as them. */
    public static function passed(string $guard, Authenticatable $user): array
    {
        return [self::PASSED => [$guard => self::user($user)]];
    }

    public function hasPassed(Request $request, Authenticatable $user): bool
    {
        $passed = $request->session()->get(self::PASSED);

        return is_array($passed) && ($passed[$this->panel->guard] ?? null) === self::user($user);
    }

    public function forgetPassed(Request $request): void
    {
        $passed = $request->session()->get(self::PASSED);
        $request->session()->put(self::PASSED, array_diff_key(is_array($passed) ? $passed : [], [$this->panel->guard => true]));
    }

    public function forget(Request $request): void
    {
        $request->session()->forget([self::PENDING, self::PREPARED, self::FAILED]);
    }

    /** Notes that the panel refused an answer, and tells whether it had refused one to the same challenge. */
    public function fail(Request $request, Authenticatable $user): bool
    {
        $isRepeated = $request->session()->get(self::FAILED) === self::user($user);
        $request->session()->put(self::FAILED, self::user($user));

        return $isRepeated;
    }

    /** Whether the factor sent a code to this browser, or null before it was asked to: a reload of the page sends no other. */
    public function isPrepared(Request $request, Authenticatable $user, string $factor): ?bool
    {
        $isSent = $this->prepared($request, $user)[$factor] ?? null;

        return is_bool($isSent) ? $isSent : null;
    }

    public function prepare(Request $request, Authenticatable $user, string $factor, bool $isSent): void
    {
        $request->session()->put(self::PREPARED, ['user' => self::user($user), 'factors' => [...$this->prepared($request, $user), $factor => $isSent]]);
    }

    /** @return array<mixed> */
    private function prepared(Request $request, Authenticatable $user): array
    {
        $held = $request->session()->get(self::PREPARED);

        return is_array($held) && ($held['user'] ?? null) === self::user($user) && is_array($held['factors'] ?? null) ? $held['factors'] : [];
    }

    private static function user(Authenticatable $user): string
    {
        $id = $user->getAuthIdentifier();

        return $user::class.':'.(is_scalar($id) ? $id : '');
    }
}
