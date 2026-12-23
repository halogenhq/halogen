<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\HasSocialLogin;
use Halogen\Accounts\LoginFlow;
use Halogen\Accounts\SocialAccount;
use Halogen\Accounts\SocialLogin;
use Halogen\Http\Catalog;
use Halogen\Http\LoginThrottle;
use Halogen\Http\PanelGuard;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\Status;
use Illuminate\Auth\Events\Lockout;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Laravel\Socialite\Two\InvalidStateException;
use Symfony\Component\HttpFoundation\RedirectResponse as Redirect;

/** @internal */
final readonly class SocialLoginController
{
    public function __construct(private PanelDefinition $panel, private SocialLogin $social) {}

    public function create(string $provider): Redirect
    {
        return $this->social->driver($this->social->find($provider) ?? abort(404))->redirect();
    }

    public function store(Request $request, PanelGuard $guard, LoginThrottle $throttle, LoginFlow $flow, string $provider): RedirectResponse
    {
        $offered = $this->social->find($provider) ?? abort(404);
        if ($request->query('error') === 'access_denied') {
            return $this->refuse('auth.social.cancelled');
        }
        try {
            $account = SocialAccount::of($provider, $this->social->driver($offered)->user());
        } catch (InvalidStateException) {
            // Someone else's login, or one that this browser is done with.
            abort(403);
        }
        $login = "{$provider}:{$account->id}";
        if ($throttle->attempt($request, $login) !== null) {
            event(new Lockout($request));

            return $this->refuse('auth.social.throttled');
        }
        $user = $guard->checkFound(fn (): ?Authenticatable => $this->userOf($account), false);
        if ($user === null) {
            return $this->refuse('auth.social.failed');
        }
        $throttle->forgive($request, $login);

        return $flow->afterPassword($request, $user, false);
    }

    private function userOf(SocialAccount $account): ?Authenticatable
    {
        /** @var class-string<HasSocialLogin> $users As the panel's boot checks. */
        $users = $this->panel->userModel();

        return $account->id === '' ? null : $users::findForSocialLogin($account);
    }

    private function refuse(string $message): RedirectResponse
    {
        Notification::make(Catalog::current()->message($message))->status(Status::Danger)->send();

        return redirect($this->panel->loginUrl());
    }
}
