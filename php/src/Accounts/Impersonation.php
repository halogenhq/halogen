<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Http\Answers;
use Halogen\Http\Catalog;
use Halogen\Http\PanelAccess;
use Halogen\Http\PanelGuard;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Auth\Access\Response;
use Illuminate\Auth\SessionGuard;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Events\Dispatcher;
use Illuminate\Contracts\Routing\UrlGenerator;
use Illuminate\Contracts\Session\Session;
use Illuminate\Events\NullDispatcher;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;

/**
 * A user who acts as another in this browser. The session says who, and which panel let them.
 *
 * @internal
 */
#[Scoped]
final readonly class Impersonation
{
    private const string KEY = 'halogen.impersonation';

    // The action's run sends the browser there.
    private const int LINK_SECONDS = 60;

    public function __construct(
        private PanelDefinition $panel,
        private Panels $panels,
        private PanelGuard $guard,
        private PanelAccess $access,
        private Answers $answers,
        private SecondFactorSession $factors,
        private UrlGenerator $url,
        private Dispatcher $events,
    ) {}

    /** Whether the user may act as the other, which the action, its run and its link each ask. */
    public function inspect(Request $request, ?Authenticatable $user, ?Authenticatable $other): Response
    {
        $message = match (true) {
            ! $this->panel->accounts->impersonates || ! $user instanceof HasImpersonation || ! $user->canImpersonate() || $this->isActive($request) => 'denied',
            ! $other instanceof HasImpersonation || self::key($user) === self::key($other) || ! $other->canBeImpersonated() => 'protected',
            ! $this->access->admits($other) => 'no_access',
            default => null,
        };

        return $message === null ? Response::allow() : Response::deny(Catalog::current()->message("auth.impersonation.{$message}"));
    }

    /** A link that acts as the other, for the user alone. */
    public function link(Authenticatable $user, Authenticatable $other): string
    {
        return url($this->url->temporarySignedRoute(
            "halogen.{$this->panel->id}.impersonation.store",
            now()->addSeconds(self::LINK_SECONDS),
            ['user' => self::key($other), 'by' => self::key($user)],
            absolute: false,
        ));
    }

    public function find(string $key): ?Authenticatable
    {
        return $this->guard->guard()->getProvider()->retrieveById($key);
    }

    public function begin(Request $request, Authenticatable $user, Authenticatable $other): void
    {
        $held = self::started($this->panel, $this->guard->guard(), $user, $other, $this->factors->hasPassed($request, $user));
        // The session gets a user now. One whom the application logs in for each request has no login there to count from.
        if (! $request->session()->has($this->guard->guard()->getName())) {
            IdleLogin::start($request->session(), $this->panel->guard, self::key($user));
        }
        $this->switchTo($other);
        $this->factors->forgetPassed($request);
        $request->session()->put(self::name($this->panel->guard), $held);
    }

    /** @return array{panel: string, user: string, by: string, password: string, passed: bool} */
    private static function started(PanelDefinition $panel, SessionGuard $guard, Authenticatable $user, Authenticatable $other, bool $hasPassed): array
    {
        return [
            'panel' => $panel->id,
            'user' => self::key($other),
            'by' => self::key($user),
            // Of the impersonator, whose own sessions a change of their password ends.
            'password' => $guard->hashPasswordForCookie($user->getAuthPassword()),
            'passed' => $hasPassed,
        ];
    }

    /** @return array<string, array<string, mixed>> What the session of the other holds, for a test that starts there. */
    public static function seeded(PanelDefinition $panel, SessionGuard $guard, Authenticatable $user, Authenticatable $other): array
    {
        return [self::name($panel->guard) => self::started($panel, $guard, $user, $other, true)];
    }

    /** @return ?Authenticatable The impersonator, who is back in their own account. Null where this panel holds none. */
    public function end(Request $request): ?Authenticatable
    {
        $held = $this->held($request);
        $user = $held === null || $held['panel'] !== $this->panel->id ? null : $this->find($held['by']);
        if ($held === null || $user === null) {
            return null;
        }
        $this->switchTo($user);
        $request->session()->forget(self::name($this->panel->guard));
        $held['passed'] ? $this->factors->pass($request, $user) : $this->factors->forgetPassed($request);

        return $user;
    }

    /** Whether the user logged in is one whom another acts as. */
    public function isActive(Request $request): bool
    {
        return $this->held($request) !== null;
    }

    /** The panel that it started in let the impersonator in, whose second factor covers the user's there alone. */
    public function covers(Request $request, Authenticatable $user): bool
    {
        $held = $this->held($request);

        return $held !== null && $held['panel'] === $this->panel->id && $held['user'] === self::key($user);
    }

    /** The key of the user who acts as the one logged in, for a test. */
    public static function by(string $guard, Session $session): ?string
    {
        return self::holds($session->get(self::name($guard)), Auth::guard($guard)->user())['by'] ?? null;
    }

    public function stopUrl(Request $request): ?string
    {
        $held = $this->held($request);

        return $held === null ? null : $this->panels->get($held['panel'])->url('impersonation');
    }

    /** Whether the impersonator could still start it: with the password that they logged in with, and let in by the panel. */
    public function isAllowed(Request $request): bool
    {
        $held = $this->held($request);
        if ($held === null) {
            return true;
        }
        $panel = array_find($this->panels->all(), fn (PanelDefinition $panel): bool => $panel->id === $held['panel']);
        $user = $this->find($held['by']);

        return $panel !== null && $panel->accounts->impersonates && $user instanceof HasImpersonation && $user->canImpersonate()
            && hash_equals($held['password'], $this->guard->guard()->hashPasswordForCookie($user->getAuthPassword()))
            && (new PanelAccess($panel, $this->answers))->admits($user);
    }

    /**
     * What the session holds of the user logged in. The host may have logged another one in over it, whom it has nothing to do
     * with.
     *
     * @return array{panel: string, user: string, by: string, password: string, passed: bool}|null
     */
    private function held(Request $request): ?array
    {
        return self::holds($request->hasSession() ? $request->session()->get(self::name($this->panel->guard)) : null, Auth::user());
    }

    /** @return array{panel: string, user: string, by: string, password: string, passed: bool}|null */
    private static function holds(mixed $held, ?Authenticatable $user): ?array
    {
        if (! is_array($held) || $user === null) {
            return null;
        }
        /** @var array{panel: string, user: string, by: string, password: string, passed: bool} $held As `begin()` put it. */

        return $held['user'] === self::key($user) ? $held : null;
    }

    // Two guards of one session may each have an impersonation.
    private static function name(string $guard): string
    {
        return self::KEY.".{$guard}";
    }

    // Neither switch is a login of either user, which the activity log, the recent logins and the host's listeners would count.
    private function switchTo(Authenticatable $user): void
    {
        $guard = $this->guard->guard();
        $events = $guard->getDispatcher() ?? $this->events;
        $guard->setDispatcher(new NullDispatcher($events));
        try {
            $guard->login($user);
        } finally {
            $guard->setDispatcher($events);
        }
    }

    private static function key(Authenticatable $user): string
    {
        $id = $user->getAuthIdentifier();

        return is_scalar($id) ? (string) $id : '';
    }
}
