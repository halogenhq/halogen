<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Events\LoggedOutForInactivity;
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
 * How long the user logged in has done nothing. The session keeps the time for all of the application's panels, and each ends
 * the login after its own limit.
 *
 * @internal
 */
final readonly class IdleLogin
{
    private const string ACTIVE = 'halogen.active';

    private const string ENDED = 'halogen.idle_logout';

    public function __construct(private PanelDefinition $panel, private Panels $panels, private PanelGuard $guard) {}

    /** Whether a panel that the login opens has a limit, which the user's work in this one counts for. */
    public function isCounted(): bool
    {
        return array_any($this->panels->all(), fn (PanelDefinition $panel): bool => $panel->accounts->idleSeconds !== null && $panel->guard === $this->panel->guard);
    }

    /** Counts the request, or ends the login that it came too late for, and tells whether it did. */
    public function check(Request $request): bool
    {
        if (Auth::user() === null || ! $this->isHeld($request) || ! $this->isCounted()) {
            return false;
        }
        $limit = $this->panel->accounts->idleSeconds;
        $activeAt = $this->activeAt($request);
        if ($limit !== null && ($activeAt === null || self::since($activeAt) >= $limit)) {
            $this->end($request, $activeAt === null ? null : $limit);

            return true;
        }
        if ($activeAt !== null && ! SessionUse::isReadOnly($request)) {
            $this->start($request, $this->user($request));
        }

        return false;
    }

    /** The user whom the application logs in for each request, as a test does. They aren't in the session, though another user may be, and are never idle. */
    public function acting(Request $request): ?string
    {
        return Auth::user() === null || $this->isHeld($request) || ! $this->isCounted() ? null : $this->user($request);
    }

    /** An impersonation puts one who acts in the session, whose time counts from there. */
    public function startActing(Request $request, string $user): void
    {
        if ($this->isHeld($request)) {
            $this->start($request, $user);
        }
    }

    private function start(Request $request, string $user): void
    {
        $request->session()->put($this->key(), ['user' => $user, 'at' => now()->getTimestamp()]);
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

    /** The limit that ended this browser's last login. */
    public static function endedAfter(Request $request): ?int
    {
        $seconds = $request->hasSession() ? $request->session()->get(self::ENDED) : null;

        return is_int($seconds) ? $seconds : null;
    }

    public static function forgetEnd(Request $request): void
    {
        $request->session()->forget(self::ENDED);
    }

    /** Null where a "Remember me" cookie alone made the login. */
    private function activeAt(Request $request): ?int
    {
        $user = $this->user($request);
        $held = $request->session()->get($this->key());
        $at = is_array($held) && ($held['user'] ?? null) === $user && is_int($held['at'] ?? null) ? $held['at'] : null;
        $loggedInAt = PasswordConfirmation::loggedInAt($request, $this->panel->guard, $user);

        return max($at, $loggedInAt);
    }

    /** @param int|null $limit Null where the login had no time to run out. */
    private function end(Request $request, ?int $limit): void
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
        if ($limit !== null) {
            $request->session()->put(self::ENDED, $limit);
            Dispatch::event(new LoggedOutForInactivity($this->panel->id, $user === null ? null : RecordKey::of($user->getAuthIdentifier()), $request->ip()));
        }
    }

    /** The ID of the one at the keyboard, who may act as another. */
    private function user(Request $request): string
    {
        return Impersonation::by($this->panel->guard, $request->session()) ?? (string) $this->guard->guard()->id();
    }

    private function key(): string
    {
        return self::ACTIVE.".{$this->panel->guard}";
    }

    private static function since(int $at): int
    {
        return max(0, now()->getTimestamp() - $at);
    }
}
