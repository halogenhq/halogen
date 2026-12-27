<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\LoginFlow;
use Halogen\Accounts\MultiFactor\PasskeyFactor;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\FormPage;
use Halogen\Http\Catalog;
use Halogen\Http\LoginThrottle;
use Halogen\Http\PanelGuard;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Auth\Events\Lockout;
use Illuminate\Contracts\Auth\UserProvider;
use Illuminate\Contracts\Container\Container;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;

/** @internal */
final readonly class PasskeyLoginController
{
    public const int OPTIONS_PER_MINUTE = 60;

    public function create(Request $request, PasskeyFactor $passkeys): JsonResponse
    {
        return response()->json($passkeys->startLogin(SecondFactorSession::name($request)))->header('Cache-Control', 'no-store');
    }

    public function store(Request $request, PasskeyFactor $passkeys, PanelGuard $guard, LoginThrottle $throttle, LoginFlow $flow, PanelDefinition $panel): RedirectResponse
    {
        $wait = $throttle->attempt($request, null);
        if ($wait !== null) {
            event(new Lockout($request));
            throw ValidationException::withMessages(['credential' => Catalog::current()->choice('auth.throttled', $wait)]);
        }
        $credential = $request->input('credential');
        $isRemembered = $request->boolean('remember') && $panel->accounts->idleSeconds === null;
        $user = $guard->checkFound(
            fn (UserProvider $users) => is_string($credential) ? $passkeys->login(SecondFactorSession::name($request), $credential, $users) : null,
            $isRemembered,
        ) ?? throw ValidationException::withMessages(['credential' => Catalog::current()->message('auth.login.passkey.failed')]);
        $throttle->forgive($request, null);

        return $flow->finish($request, $user, $isRemembered);
    }

    /**
     * Where a password manager sends its user to add a passkey and to manage theirs. It asks without the user's cookies, so a
     * panel with tenants points at its home, which leads the user to theirs.
     */
    public function endpoints(Panels $panels, Container $container, string $panel): JsonResponse
    {
        $definition = $panels->get($panel);
        $profile = $definition->tenant === null ? $container->make((string) $definition->accounts->profile) : null;
        $url = $definition->url($profile instanceof FormPage ? $profile->slug() : '');

        return response()->json(['enroll' => $url, 'manage' => $url])->header('Cache-Control', 'public, max-age=3600');
    }
}
