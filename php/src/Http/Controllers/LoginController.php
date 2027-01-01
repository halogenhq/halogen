<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountForm;
use Halogen\Accounts\IdleLogin;
use Halogen\Accounts\LoginFlow;
use Halogen\Accounts\SocialLogin;
use Halogen\Http\Catalog;
use Halogen\Http\FirstPaint;
use Halogen\Http\LoginThrottle;
use Halogen\Http\PanelGuard;
use Halogen\Icons\IconDrawings;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Illuminate\Auth\Events\Lockout;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;
use Symfony\Component\HttpFoundation\Response as Redirect;

/** @internal */
final readonly class LoginController
{
    public function __construct(private PanelDefinition $panel, private AccountForm $form) {}

    public function show(Request $request, SocialLogin $social): Response
    {
        $accounts = $this->panel->accounts;
        $buttons = $social->buttons();
        $form = $accounts->hasPasswordLogin ? $this->form->schema($this->form->page($accounts->login)) : null;
        $icons = IconDrawings::in($form, $buttons);
        $idle = IdleLogin::endedAfter($request);
        $hasExpired = IdleLogin::hasExpired($request);
        if ($idle !== null || $hasExpired) {
            // Each tab keeps a history of its own.
            Inertia::clearHistory();
        }

        return Inertia::render(PageComponent::AuthLogin->value, [
            ...($form === null ? [] : ['form' => $form, 'url' => $this->panel->url('login')]),
            ...($icons === null ? [] : ['iconNodes' => $icons]),
            ...($idle === null ? [] : ['idleTimeout' => $idle]),
            ...($hasExpired ? ['hasExpired' => true] : []),
            ...($buttons === [] ? [] : ['socialProviders' => $buttons]),
            ...($accounts->registration === null ? [] : ['registrationUrl' => $this->panel->url('register')]),
            ...($accounts->hasPasskeyLogin ? ['passkeyLoginUrl' => $this->panel->url('login/passkey')] : []),
            ...($accounts->resetsPasswords() ? ['requestPasswordResetUrl' => $this->panel->url('forgot-password')] : []),
        ]);
    }

    public function store(Request $request, PanelGuard $guard, LoginThrottle $throttle, LoginFlow $flow): Redirect
    {
        // Here, since cached routes outlive a change of the panel.
        abort_unless($this->panel->accounts->hasPasswordLogin, 404);
        try {
            return $this->login($request, $guard, $throttle, $flow);
        } catch (ValidationException $refusal) {
            FirstPaint::keep($request, $this->panel->accounts->loginField);

            throw $refusal;
        }
    }

    /** @throws ValidationException */
    private function login(Request $request, PanelGuard $guard, LoginThrottle $throttle, LoginFlow $flow): Redirect
    {
        $catalog = Catalog::current();
        $page = $this->form->page($this->panel->accounts->login);
        $data = $this->form->data($page, FirstPaint::sent($request));
        $wait = $throttle->attempt($request, $data->login);
        if ($wait !== null) {
            event(new Lockout($request));
            throw ValidationException::withMessages([$this->panel->accounts->loginField => $catalog->choice('auth.throttled', $wait)]);
        }
        $page->authenticate($request, $data);
        $isRefused = false;
        $user = $guard->check($data->login, $data->password, $data->remember, $isRefused);
        if ($user === null) {
            $message = $isRefused && config()->boolean('app.debug') ? 'auth.login.refused' : 'auth.login.failed';
            throw ValidationException::withMessages([$this->panel->accounts->loginField => $catalog->message($message)]);
        }
        $throttle->forgive($request, $data->login);

        return $flow->afterPassword($request, $user, $data->password, $data->remember);
    }
}
