<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Events\LoggedOutForInactivity;
use Halogen\Events\LoginExpired;
use Halogen\Http\PanelGuard;
use Halogen\Http\SessionUse;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Support\Dispatch;
use Halogen\Support\RecordKey;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Inertia\Inertia;

/**
 * How long the user logged in has done nothing, and how long their login has lasted. The session keeps both times for all of the
 * application's panels, and each ends the login after its own limits.
 *
 * @internal
 */
final readonly class IdleLogin
{
    private const string ACTIVE = 'halogen.active';

    // When one whom the application logged in for a request came into the session, whose login nobody noted.
    private const string ENTERED = 'halogen.entered';

    private const string ENDED = 'halogen.idle_logout';

    private const string EXPIRED = 'halogen.login_expired';

    public function __construct(private PanelDefinition $panel, private Panels $panels, private PanelGuard $guard) {}

    /** Whether a panel that the login opens has a limit, which the user's work in this one counts for. */
    public function isCounted(): bool
    {
        return array_any($this->panels->all(), fn (PanelDefinition $panel): bool => $panel->accounts->idleSeconds !== null && $panel->guard === $this->panel->guard);
    }

    /** Counts the request, or ends the login that it came too late for, and tells whether it did. */
    public function check(Request $request): bool
    {
        if (! $this->isLimited() || Auth::user() === null || ! $this->isHeld($request)) {
            return false;
        }
        [$limit, $lifetime] = [$this->panel->accounts->idleSeconds, $this->panel->accounts->lifetimeSeconds];
        [$activeAt, $loggedInAt] = [$this->activeAt($request), $this->loggedInAt($request)];
        // A "Remember me" cookie alone made a login whose time nobody knows.
        $isUnknown = $limit !== null && $activeAt === null || $lifetime !== null && $loggedInAt === null;
        $hasIdled = $limit !== null && $activeAt !== null && self::since($activeAt) >= $limit;
        $hasExpired = $lifetime !== null && $loggedInAt !== null && self::since($loggedInAt) >= $lifetime;
        if ($isUnknown || $hasIdled || $hasExpired) {
            $this->end($request, match (true) {
                $hasIdled => LoggedOutForInactivity::class,
                $hasExpired => LoginExpired::class,
                default => null,
            });

            return true;
        }
        if ($activeAt !== null && ! SessionUse::isReadOnly($request)) {
            $this->note($request, self::ACTIVE, $this->user($request));
        }

        return false;
    }

    private function isLimited(): bool
    {
        return $this->panel->accounts->lifetimeSeconds !== null || $this->isCounted();
    }

    /** The user whom the application logs in for each request, as a test does. They aren't in the session, though another user may be, and are never idle. */
    public function acting(Request $request): ?string
    {
        return ! $this->isLimited() || Auth::user() === null || $this->isHeld($request) ? null : $this->user($request);
    }

    /** An impersonation puts one who acts in the session, whose time counts from there. */
    public function startActing(Request $request, string $user): void
    {
        if ($this->isHeld($request)) {
            $this->note($request, self::ENTERED, $user);
            $this->note($request, self::ACTIVE, $user);
        }
    }

    private function note(Request $request, string $key, string $user): void
    {
        $request->session()->put($this->key($key), ['user' => $user, 'at' => now()->getTimestamp()]);
    }

    private function isHeld(Request $request): bool
    {
        $id = $request->session()->get($this->guard->guard()->getName());

        return $id !== null && (string) RecordKey::of($id) === (string) $this->guard->guard()->id();
    }

    /** Of a login that `check()` let through. */
    public function secondsLeft(Request $request): ?int
    {
        $limit = $this->panel->accounts->idleSeconds;

        return $limit === null ? null : $limit - self::since($this->activeAt($request) ?? now()->getTimestamp());
    }

    /** Until the login ends, whatever the user does. The whole limit for one whom the application logs in for each request. */
    public function loginSecondsLeft(Request $request): ?int
    {
        $limit = $this->panel->accounts->lifetimeSeconds;

        return $limit === null ? null : max(1, $limit - self::since($this->loggedInAt($request) ?? now()->getTimestamp()));
    }

    /** The limit that ended this browser's last login. */
    public static function endedAfter(Request $request): ?int
    {
        $seconds = $request->hasSession() ? $request->session()->get(self::ENDED) : null;

        return is_int($seconds) ? $seconds : null;
    }

    /** Whether this browser's last login reached the panel's limit. */
    public static function hasExpired(Request $request): bool
    {
        return $request->hasSession() && $request->session()->has(self::EXPIRED);
    }

    public static function forgetEnd(Request $request): void
    {
        $request->session()->forget([self::ENDED, self::EXPIRED]);
    }

    /** Null where a "Remember me" cookie alone made the login. */
    private function activeAt(Request $request): ?int
    {
        return max($this->notedAt($request, self::ACTIVE), $this->loggedInAt($request));
    }

    private function loggedInAt(Request $request): ?int
    {
        return max($this->notedAt($request, self::ENTERED), PasswordConfirmation::loggedInAt($request, $this->panel->guard, $this->user($request)));
    }

    private function notedAt(Request $request, string $key): ?int
    {
        $held = $request->session()->get($this->key($key));

        return is_array($held) && ($held['user'] ?? null) === $this->user($request) && is_int($held['at'] ?? null) ? $held['at'] : null;
    }

    /** @param class-string<LoggedOutForInactivity|LoginExpired>|null $event Null where the login had no time to run out. */
    private function end(Request $request, ?string $event): void
    {
        // The session stays as it was, for the visit that follows.
        if (SessionUse::isReadOnly($request)) {
            $this->guard->guard()->logoutCurrentDevice();

            return;
        }
        $user = $this->guard->guard()->getProvider()->retrieveById($this->user($request));
        $this->guard->guard()->logoutCurrentDevice();
        // Under the same ID, which another tab leaves with at the same time. The next login changes it.
        $request->session()->flush();
        $request->session()->regenerateToken();
        Inertia::clearHistory();
        if ($event !== null) {
            $isIdle = $event === LoggedOutForInactivity::class;
            $request->session()->put($isIdle ? self::ENDED : self::EXPIRED, $isIdle ? $this->panel->accounts->idleSeconds : true);
            Dispatch::event(new $event($this->panel->id, $user === null ? null : RecordKey::of($user->getAuthIdentifier()), $request->ip()));
        }
    }

    /** The ID of the one at the keyboard, who may act as another. */
    private function user(Request $request): string
    {
        return Impersonation::by($this->panel->guard, $request->session()) ?? (string) $this->guard->guard()->id();
    }

    private function key(string $name): string
    {
        return "{$name}.{$this->panel->guard}";
    }

    private static function since(int $at): int
    {
        return max(0, now()->getTimestamp() - $at);
    }
}
