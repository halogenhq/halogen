<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\LoginFlow;
use Halogen\Accounts\MultiFactor\FactorAnswer;
use Halogen\Accounts\MultiFactor\FactorThrottle;
use Halogen\Accounts\MultiFactor\PendingLogin;
use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Events\SecondFactorFailed;
use Halogen\Http\Catalog;
use Halogen\Http\PanelAccess;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Halogen\Schema\Status;
use Halogen\Support\Dispatch;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

/**
 * Asks for the second factor of a login under way, and of a user who logged in without it, as a remembered one does.
 *
 * @internal
 */
final readonly class MultiFactorChallengeController
{
    public function __construct(private PanelDefinition $panel, private PanelAccess $access, private SecondFactors $factors, private SecondFactorSession $session, private LoginFlow $flow) {}

    public function show(Request $request): Response|RedirectResponse
    {
        $login = $this->login($request);
        if ($login instanceof RedirectResponse) {
            return $login;
        }

        return Inertia::render(PageComponent::AuthMultiFactorChallenge->value, [
            ...$this->factors->ask($request, $login->user)->props($this->flow->challengeUrl()),
            'hasRecovery' => $this->factors->hasRecovery($login->user),
            'isLoggedIn' => Auth::check(),
            'loginUrl' => $this->panel->loginUrl(),
        ]);
    }

    public function store(Request $request, FactorThrottle $throttle): RedirectResponse
    {
        $login = $this->login($request);
        if ($login instanceof RedirectResponse) {
            return $login;
        }
        $user = $login->user;
        $answer = FactorAnswer::from($request);
        $throttle->count($user);
        if (! $this->factors->verify($request, $user, $answer)) {
            $id = $user->getAuthIdentifier();
            $factor = $answer->recoveryCode !== '' ? 'recovery_code' : (isset($this->factors->of($user)[$answer->factor]) ? $answer->factor : null);
            Dispatch::event(new SecondFactorFailed($this->panel->id, is_int($id) || is_string($id) ? $id : null, $factor, $request->ip(), $this->session->fail($request, $user)));
            throw ValidationException::withMessages([$answer->field() => Catalog::current()->message($answer->message())]);
        }
        if (! Auth::check()) {
            return $this->flow->finish($request, $user, $login->isRemembered);
        }
        $request->session()->regenerate(destroy: true);
        $this->session->pass($request, $user);

        return redirect($this->flow->intended($request));
    }

    public function resend(Request $request): RedirectResponse
    {
        $login = $this->login($request);
        if ($login instanceof RedirectResponse) {
            return $login;
        }
        $this->factors->resend($request, $login->user);
        SecondFactors::tellSent();

        return redirect()->back(fallback: $this->flow->challengeUrl());
    }

    private function login(Request $request): PendingLogin|RedirectResponse
    {
        $user = Auth::user();
        if ($user !== null) {
            $this->access->inspect($user)->authorize();

            return $this->factors->awaitsChallenge($request, $user) ? new PendingLogin($user, false) : redirect($this->flow->intended($request));
        }
        $login = $this->session->pending($request);
        if ($login !== null && $this->factors->isEnabled($login->user)) {
            $this->access->inspect($login->user)->authorize();

            return $login;
        }
        if ($this->session->hasPending($request)) {
            $this->session->forget($request);
            Notification::make(Catalog::current()->message('auth.multi_factor.challenge.expired'))->status(Status::Warning)->send();
        }

        return redirect($this->panel->loginUrl());
    }
}
