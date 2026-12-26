<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountThrottle;
use Halogen\Accounts\MultiFactor\FactorAnswer;
use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Accounts\PasswordConfirmation;
use Halogen\Events\PasswordConfirmationFailed;
use Halogen\Events\PasswordConfirmed;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Halogen\Support\Dispatch;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Hashing\Hasher;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;
use SensitiveParameter;

/** @internal */
final readonly class ConfirmPasswordController
{
    private const int PER_MINUTE = 5;

    // From every network together, in ten minutes.
    private const int ANYWHERE = 20;

    public function __construct(private PanelDefinition $panel, private PasswordConfirmation $confirmation, private SecondFactors $factors, private SecondFactorSession $session) {}

    public function show(Request $request): Response|JsonResponse
    {
        $user = Auth::user() ?? throw new AuthorizationException;

        $props = [
            ...$this->factors->ask($request, $user)->props($this->confirmation->url()),
            'cancelUrl' => $this->confirmation->returnUrl($request),
            'hasPassword' => (string) $user->getAuthPassword() !== '',
            'hasRecovery' => $this->factors->hasRecovery($user),
        ];

        return $request->expectsJson()
            ? new JsonResponse($props, headers: ['Cache-Control' => 'no-store'])
            : Inertia::render(PageComponent::AuthConfirmPassword->value, $props);
    }

    public function store(Request $request, AccountThrottle $throttle, Hasher $hasher): RedirectResponse|JsonResponse
    {
        $user = Auth::user() ?? throw new AuthorizationException;
        $id = Auth::id();
        // Who has the password alone, from a session left open, gets no further than at the login.
        $answer = $this->factors->isEnabled($user) ? FactorAnswer::from($request) : null;
        $field = $answer?->field() ?? 'password';
        $network = AccountThrottle::network($request);
        $own = "{$id}|{$network}";
        // Counted before the check, so that several at once can't all pass.
        $waits = [
            $throttle->hit('confirm-password', $own, self::PER_MINUTE),
            $throttle->hit('confirm-password-user', (string) $id, self::ANYWHERE, 600),
            $throttle->hit('confirm-password-network', $network, $this->panel->loginRateLimit),
        ];
        AccountThrottle::refuse($field, max($waits));
        if ($answer === null ? ! self::isPassword($request->input('password'), $user, $hasher) : ! $this->factors->verify($request, $user, $answer)) {
            Dispatch::event(new PasswordConfirmationFailed($this->panel->id, $id, $request->ip()));
            throw ValidationException::withMessages([$field => Catalog::current()->message($answer?->message() ?? 'auth.password_confirmation.invalid')]);
        }
        $throttle->clear('confirm-password', $own);
        $throttle->clear('confirm-password-user', (string) $id);
        $throttle->forgive('confirm-password-network', $network);
        $this->confirmation->confirm($request);
        $this->session->forget($request);
        Dispatch::event(new PasswordConfirmed($this->panel->id, $id, $request->ip()));
        $page = $this->confirmation->returnUrl($request);
        $this->confirmation->forget($request);

        return $request->expectsJson() ? new JsonResponse('', 201) : redirect($page);
    }

    public function resend(Request $request): RedirectResponse|JsonResponse
    {
        $this->factors->resend($request, Auth::user() ?? throw new AuthorizationException);

        return $request->expectsJson() ? new JsonResponse('', 202) : redirect()->back(fallback: $this->confirmation->url());
    }

    private static function isPassword(#[SensitiveParameter] mixed $password, Authenticatable $user, Hasher $hasher): bool
    {
        return is_string($password) && $password !== '' && $hasher->check($password, (string) $user->getAuthPassword());
    }
}
