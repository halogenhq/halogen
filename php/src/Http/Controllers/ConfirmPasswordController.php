<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountThrottle;
use Halogen\Accounts\PasswordConfirmation;
use Halogen\Events\PasswordConfirmationFailed;
use Halogen\Events\PasswordConfirmed;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Illuminate\Contracts\Hashing\Hasher;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

/** @internal */
final readonly class ConfirmPasswordController
{
    private const int PER_MINUTE = 5;

    // From every network together, in ten minutes.
    private const int ANYWHERE = 20;

    public function __construct(private PanelDefinition $panel, private PasswordConfirmation $confirmation) {}

    public function show(Request $request): Response
    {
        return Inertia::render(PageComponent::AuthConfirmPassword->value, [
            'cancelUrl' => $this->confirmation->returnUrl($request),
            'hasPassword' => (string) Auth::user()?->getAuthPassword() !== '',
            'hasRecovery' => false,
            'provider' => null,
            'providers' => [],
            'resendUrl' => null,
            'url' => $this->confirmation->url(),
        ]);
    }

    public function store(Request $request, AccountThrottle $throttle, Hasher $hasher): RedirectResponse
    {
        $user = Auth::user();
        $id = Auth::id();
        $network = AccountThrottle::network($request);
        $own = "{$id}|{$network}";
        // Counted before the check, so that several at once can't all pass.
        $waits = [
            $throttle->hit('confirm-password', $own, self::PER_MINUTE),
            $throttle->hit('confirm-password-user', (string) $id, self::ANYWHERE, 600),
            $throttle->hit('confirm-password-network', $network, $this->panel->loginRateLimit),
        ];
        AccountThrottle::refuse('password', max($waits));
        $password = $request->input('password');
        if ($user === null || ! is_string($password) || $password === '' || ! $hasher->check($password, (string) $user->getAuthPassword())) {
            event(new PasswordConfirmationFailed($this->panel->id, $id, $request->ip()));
            throw ValidationException::withMessages(['password' => Catalog::current()->message('auth.password_confirmation.invalid')]);
        }
        $throttle->clear('confirm-password', $own);
        $throttle->clear('confirm-password-user', (string) $id);
        $throttle->forgive('confirm-password-network', $network);
        $this->confirmation->confirm($request);
        event(new PasswordConfirmed($this->panel->id, $id, $request->ip()));
        $page = $this->confirmation->returnUrl($request);
        $this->confirmation->forget($request);

        return redirect($page);
    }
}
