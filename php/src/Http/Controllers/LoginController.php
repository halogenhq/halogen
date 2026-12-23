<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountForm;
use Halogen\Http\Catalog;
use Halogen\Http\FirstPaint;
use Halogen\Http\LoginThrottle;
use Halogen\Http\PanelGuard;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Illuminate\Auth\Events\Lockout;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

/** @internal */
final readonly class LoginController
{
    public function __construct(private PanelDefinition $panel, private AccountForm $form) {}

    public function show(): Response
    {
        $accounts = $this->panel->accounts;

        return Inertia::render(PageComponent::AuthLogin->value, [
            'form' => $this->form->schema($this->form->page($accounts->login)),
            'url' => $this->panel->url('login'),
            ...($accounts->registration === null ? [] : ['registrationUrl' => $this->panel->url('register')]),
            ...($accounts->resetsPasswords() ? ['requestPasswordResetUrl' => $this->panel->url('forgot-password')] : []),
        ]);
    }

    public function store(Request $request, PanelGuard $guard, LoginThrottle $throttle): RedirectResponse
    {
        try {
            return $this->login($request, $guard, $throttle);
        } catch (ValidationException $refusal) {
            FirstPaint::keep($request);

            throw $refusal;
        }
    }

    /** @throws ValidationException */
    private function login(Request $request, PanelGuard $guard, LoginThrottle $throttle): RedirectResponse
    {
        $catalog = Catalog::current();
        $page = $this->form->page($this->panel->accounts->login);
        $data = $this->form->data($page, FirstPaint::sent($request));
        $wait = $throttle->attempt($request, $data->email);
        if ($wait !== null) {
            event(new Lockout($request));
            throw ValidationException::withMessages(['email' => $catalog->choice('auth.throttled', $wait)]);
        }
        $page->authenticate($request, $data);
        if (! $guard->login($data->email, $data->password, $data->remember)) {
            throw ValidationException::withMessages(['email' => $catalog->message('auth.login.failed')]);
        }
        $throttle->forgive($request, $data->email);

        return redirect($this->intended($request));
    }

    // Laravel keeps one intended page for the whole application, and another part's isn't a page of the panel.
    private function intended(Request $request): string
    {
        $intended = $request->session()->pull('url.intended');
        $isOwn = is_string($intended) && Str::startsWith(Str::before($intended, '?').'/', rtrim($this->panel->url(), '/').'/');

        return $isOwn ? $intended : $this->panel->url();
    }
}
