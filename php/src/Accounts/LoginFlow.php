<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Accounts\MultiFactor\FortifyChallenge;
use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Http\PanelGuard;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use SensitiveParameter;
use Symfony\Component\HttpFoundation\Response;

/**
 * Where a user goes once they showed who they are.
 *
 * @internal
 */
final readonly class LoginFlow
{
    public function __construct(
        private PanelDefinition $panel,
        private PanelGuard $guard,
        private SecondFactors $factors,
        private SecondFactorSession $session,
        private FortifyChallenge $fortify,
    ) {}

    /** Logs the user in, or asks for the second factor that they have, of the panel's before Fortify's. */
    public function afterPassword(Request $request, Authenticatable $user, #[SensitiveParameter] string $password, bool $isRemembered): Response
    {
        if ($this->factors->isEnabled($user) || ! $this->fortify->isEnabled($user)) {
            return $this->afterSocialLogin($request, $user, $isRemembered);
        }
        redirect()->setIntendedUrl($this->next($request));

        return $this->fortify->ask($request, $user, $password, $isRemembered) ?? $this->finish($request, $user, $isRemembered);
    }

    /** Logs the user in, or asks for the second factor of the panel that they have. Fortify asks for its own after a password alone. */
    public function afterSocialLogin(Request $request, Authenticatable $user, bool $isRemembered = false): RedirectResponse
    {
        if (! $this->factors->isEnabled($user)) {
            return $this->finish($request, $user, $isRemembered);
        }
        $this->session->begin($request, $user, $isRemembered);

        return redirect($this->challengeUrl());
    }

    /** Logs in a user who passed all that the panel asks of them. */
    public function finish(Request $request, Authenticatable $user, bool $isRemembered): RedirectResponse
    {
        $this->logIn($request, $user, $isRemembered);

        return redirect($this->intended($request));
    }

    public function logIn(Request $request, Authenticatable $user, bool $isRemembered = false): void
    {
        $this->guard->guard()->login($user, $isRemembered);
        // Who had none to pass is asked in this browser too once they set one up in another.
        if ($this->factors->isEnabled($user)) {
            $this->session->pass($request, $user);
        }
    }

    public function challengeUrl(): string
    {
        return $this->panel->url('multi-factor-authentication/challenge');
    }

    /** The page that the user asked for before the panel sent them elsewhere, which it then forgets. */
    public function intended(Request $request): string
    {
        $url = $this->next($request);
        $request->session()->forget('url.intended');

        return $url;
    }

    // Laravel keeps one intended page for the whole application, and another part's isn't a page of the panel.
    public function next(Request $request): string
    {
        $intended = $request->session()->get('url.intended');
        $isOwn = is_string($intended) && $this->panel->has($intended);

        return $isOwn ? $intended : $this->panel->url();
    }
}
