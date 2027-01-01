<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\Action\BoundAction;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Support\ConfiguredNumber;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;
use Stringable;

/**
 * Whether the user showed lately that it's them, and where they go on once they did.
 *
 * @internal
 */
final readonly class PasswordConfirmation
{
    private const string CONFIRMED = 'halogen.password_confirmed';

    private const string LOGGED_IN = 'halogen.logged_in';

    private const string RETURN = 'halogen.password_confirmation_return';

    public function __construct(private PanelDefinition $panel, private SecondFactors $factors, private CurrentTenant $tenant) {}

    /** On the host of the page that asks, since a visit can't follow it to another. */
    public function url(): string
    {
        $tenant = $this->panel->tenancy->domain === null ? null : $this->tenant->get();

        return $tenant === null ? $this->panel->url('confirm-password') : $this->panel->tenantUrl($tenant, 'confirm-password');
    }

    public function isRecent(Request $request): bool
    {
        return $this->isWithinTimeout($request, self::CONFIRMED) || $this->hasNothingToShow() && $this->isWithinTimeout($request, self::loggedIn($this->panel->guard));
    }

    /**
     * Whether a user whom the panel sends to set up their first second factor may go on from their login alone. Anywhere else, a
     * stolen session could turn a factor of its own on and confirm with that.
     */
    public function isRecentForSetUp(Request $request): bool
    {
        $user = Auth::user();

        return $user !== null && ($this->isRecent($request) || $this->factors->awaitsSetUp($user) && $this->isWithinTimeout($request, self::loggedIn($this->panel->guard)));
    }

    /** Whether the panel takes the user's password. One without a password login takes nobody's, even where the model has one. */
    public function hasPassword(Authenticatable $user): bool
    {
        return $this->panel->accounts->hasPasswordLogin && (string) $user->getAuthPassword() !== '';
    }

    /** A user with neither a password nor a second factor has only their login to show. */
    private function hasNothingToShow(): bool
    {
        $user = Auth::user();

        return $user !== null && ! $this->hasPassword($user) && ! $this->factors->isEnabled($user);
    }

    private function isWithinTimeout(Request $request, string $key): bool
    {
        $confirmed = $request->hasSession() ? $request->session()->get($key) : null;
        if (! is_array($confirmed) || ($confirmed['user'] ?? null) !== self::user($this->panel->guard, Auth::id()) || ! is_int($confirmed['at'] ?? null)) {
            return false;
        }
        $age = now()->getTimestamp() - $confirmed['at'];

        return $age >= 0 && $age < ($this->panel->accounts->confirmationSeconds ?? ConfiguredNumber::of('auth.password_timeout', 10800));
    }

    public function confirm(Request $request): void
    {
        self::record($request, self::CONFIRMED, $this->panel->guard, Auth::id());
    }

    /** @return array<string, array{user: string, at: int}> What a session holds of a user who confirmed, for a test that starts there. */
    public static function confirmed(string $guard, mixed $id): array
    {
        return [self::CONFIRMED => self::mark($guard, $id)];
    }

    public static function recordLogin(Request $request, string $guard, mixed $id): void
    {
        self::record($request, self::loggedIn($guard), $guard, $id);
    }

    /** Null for a user whom a "Remember me" cookie logged in. */
    public static function loggedInAt(Request $request, string $guard, mixed $id): ?int
    {
        $login = $request->session()->get(self::loggedIn($guard));

        return is_array($login) && ($login['user'] ?? null) === self::user($guard, $id) && is_int($login['at'] ?? null) ? $login['at'] : null;
    }

    // A login on another guard leaves this one's in place.
    private static function loggedIn(string $guard): string
    {
        return self::LOGGED_IN.".{$guard}";
    }

    private static function record(Request $request, string $key, string $guard, mixed $id): void
    {
        $request->session()->put($key, self::mark($guard, $id));
    }

    /** @return array{user: string, at: int} */
    private static function mark(string $guard, mixed $id): array
    {
        return ['user' => self::user($guard, $id), 'at' => now()->getTimestamp()];
    }

    /**
     * Refuses the action's run until the user confirms. A live validation runs nothing.
     *
     * @throws PasswordConfirmationRequired
     */
    public function checkAction(Request $request, BoundAction $action, ?string $record = null): void
    {
        if ($action->own()?->isPasswordConfirmed && ! $request->isAttemptingPrecognition()) {
            $this->check($request, $record === null ? [] : ['action' => $action->name, 'record' => $record], $record === null ? null : '/'.rawurlencode($record)."/actions/{$action->path()}");
        }
    }

    /**
     * @param  array<string, string>  $resume  What the page's query string opens again.
     * @param  string|null  $run  Where the request goes under the page, or null for any page.
     *
     * @throws PasswordConfirmationRequired
     */
    public function check(Request $request, array $resume = [], ?string $run = null): void
    {
        if (! $this->isRecent($request)) {
            throw $this->required($request, $resume, $run);
        }
    }

    /** @param array<string, string> $resume */
    public function required(Request $request, array $resume = [], ?string $run = null): PasswordConfirmationRequired
    {
        return new PasswordConfirmationRequired($this->page($request, $resume, $run), Catalog::current()->message('auth.password_confirmation.required'));
    }

    public function keep(Request $request, string $page): void
    {
        $request->session()->put(self::RETURN, $page);
    }

    public function returnUrl(Request $request): string
    {
        $page = $request->session()->get(self::RETURN);

        return is_string($page) ? $page : $this->panel->url();
    }

    public function forget(Request $request): void
    {
        $request->session()->forget(self::RETURN);
    }

    /**
     * The page of the panel that sent the request. Another's referrer leads to the panel.
     *
     * @param  array<string, string>  $resume
     */
    private function page(Request $request, array $resume, ?string $run): string
    {
        $referrer = (string) $request->headers->get('referer');
        [$page, $query] = [Str::before($referrer, '?'), parse_url($referrer, PHP_URL_QUERY)];
        if (! $this->panel->has($page) || preg_match('#/\.{1,2}(/|$)|\\\\|\#|%2e|//#i', Str::after($page, '://')) === 1) {
            return $this->panel->url();
        }
        parse_str(is_string($query) ? $query : '', $kept);
        if ($run === null || $request->url() === $page.$run) {
            $kept = [...$kept, ...$resume];
        }

        return $kept === [] ? $page : "{$page}?".http_build_query($kept, encoding_type: PHP_QUERY_RFC3986);
    }

    private static function user(string $guard, mixed $id): string
    {
        return "{$guard}:".(is_scalar($id) || $id instanceof Stringable ? $id : '');
    }
}
