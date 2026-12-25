<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Routing\Router;
use Inertia\Inertia;
use Laravel\Fortify\Contracts\RedirectsIfTwoFactorAuthenticatable;
use Laravel\Fortify\Features;
use Laravel\Fortify\Fortify;
use SensitiveParameter;
use Symfony\Component\HttpFoundation\Response;

/**
 * The two-factor authentication of a host with Laravel Fortify, on the host's own page.
 *
 * @internal
 */
final readonly class FortifyChallenge
{
    public function __construct(private PanelDefinition $panel, private Container $container) {}

    /** Whether Fortify asks the user for a second factor, on the guard that the panel logs in to. */
    public function isEnabled(Authenticatable $user): bool
    {
        return class_exists(Features::class) && Features::enabled(Features::twoFactorAuthentication())
            && config('fortify.guard') === $this->panel->guard
            && method_exists($user, 'hasEnabledTwoFactorAuthentication') && $user->hasEnabledTwoFactorAuthentication() === true;
    }

    /** The way to the challenge, or null where the host's own action asks for none. */
    public function ask(Request $request, Authenticatable $user, #[SensitiveParameter] string $password, bool $isRemembered): ?Response
    {
        $username = Fortify::username();
        // Fortify reads a login from its own form's fields, which the panel's needn't have.
        $login = Request::create($request->url(), 'POST', [
            $username => $user instanceof Model ? $user->getAttribute($username) : null, 'password' => $password, 'remember' => $isRemembered,
        ], server: ['REMOTE_ADDR' => $request->ip()]);
        $login->setLaravelSession($request->session());
        $answer = $this->container->make(RedirectsIfTwoFactorAuthenticatable::class)->handle($login, fn (): null => null);

        if ($answer === null) {
            return null;
        }
        $response = Router::toResponse($request, $answer);

        // The page is none of the panel's, so the browser leaves the panel for it.
        return $response instanceof RedirectResponse ? Inertia::location($response) : $response;
    }
}
