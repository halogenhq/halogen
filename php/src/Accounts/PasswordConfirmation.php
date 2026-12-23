<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Action\BoundAction;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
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

    private const string RETURN = 'halogen.password_confirmation_return';

    public function __construct(private PanelDefinition $panel) {}

    public function url(): string
    {
        return $this->panel->url('confirm-password');
    }

    public function isRecent(Request $request): bool
    {
        $confirmed = $request->session()->get(self::CONFIRMED);
        if (! is_array($confirmed) || ($confirmed['user'] ?? null) !== self::user($this->panel->guard, Auth::id()) || ! is_int($confirmed['at'] ?? null)) {
            return false;
        }
        $age = now()->getTimestamp() - $confirmed['at'];

        return $age >= 0 && $age < ($this->panel->accounts->confirmationSeconds ?? config()->integer('auth.password_timeout', 10800));
    }

    public function confirm(Request $request): void
    {
        self::confirmUser($request, $this->panel->guard, Auth::id());
    }

    public static function confirmUser(Request $request, string $guard, mixed $id): void
    {
        $request->session()->put(self::CONFIRMED, ['user' => self::user($guard, $id), 'at' => now()->getTimestamp()]);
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
        if ($this->isRecent($request)) {
            return;
        }
        throw new PasswordConfirmationRequired($this->page($request, $resume, $run), Catalog::current()->message('auth.password_confirmation.required'));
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
        $root = rtrim($this->panel->url(), '/');
        if (! str_starts_with("{$page}/", "{$root}/") || preg_match('#/\.{1,2}(/|$)|\\\\|\#|%2e|//#i', Str::after($page, '://')) === 1) {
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
