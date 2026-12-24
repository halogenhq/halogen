<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountForm;
use Halogen\Accounts\AccountThrottle;
use Halogen\Accounts\PasswordResets;
use Halogen\Http\Catalog;
use Halogen\Http\PanelValidator;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Halogen\Schema\Status;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Validation\Rules\Password;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

/** @internal */
final readonly class PasswordResetController
{
    private const int PER_MINUTE = 2;

    public function __construct(private PanelDefinition $panel, private AccountForm $form, private AccountThrottle $throttle, private PasswordResets $resets) {}

    public function create(): Response
    {
        return Inertia::render(PageComponent::AuthRequestPasswordReset->value, [
            'form' => $this->form->schema($this->form->page($this->panel->accounts->requestPasswordReset)),
            'loginUrl' => $this->panel->loginUrl(),
            'url' => $this->panel->url('forgot-password'),
        ]);
    }

    public function store(Request $request): RedirectResponse
    {
        $this->throttle->attempt($request, 'password-reset-request', self::PER_MINUTE);
        $page = $this->form->page($this->panel->accounts->requestPasswordReset);
        $data = $this->form->data($page, $request->request->all());
        $page->authenticate($request, $data);
        $this->resets->request($data->email);

        // The page says itself that it was sent, whether or not an account has the address.
        return redirect()->back(fallback: $this->panel->url('forgot-password'));
    }

    public function edit(Request $request, string $token): Response
    {
        $email = $request->query('email');
        $email = is_string($email) ? $email : '';

        return Inertia::render(PageComponent::AuthResetPassword->value, [
            'email' => $email,
            'form' => $this->form->schema($this->form->page($this->panel->accounts->resetPassword)),
            'isExpired' => ! $this->resets->works($email, $token),
            'requestPasswordResetUrl' => $this->panel->url('forgot-password'),
            'token' => $token,
            'url' => $this->panel->url('reset-password'),
        ]);
    }

    public function update(Request $request, PanelValidator $validator): RedirectResponse
    {
        $this->throttle->attempt($request, 'password-reset', self::PER_MINUTE, isByLogin: true);
        $sent = $request->request->all();
        /** @var array{token: string, email: string, password: string} $checked */
        $checked = $validator->make($sent, [
            'token' => 'required|string',
            'email' => 'required|string',
            'password' => ['bail', 'required', 'string', 'confirmed', Password::defaults()],
        ])->validate();
        $page = $this->form->page($this->panel->accounts->resetPassword);
        $page->authenticate($request, $this->form->data($page, $sent, [
            'email' => $checked['email'],
            'password' => $checked['password'],
            'password_confirmation' => $checked['password'],
        ]));
        $ended = $this->resets->reset($checked['email'], $checked['token'], $checked['password']);
        if ($ended === null) {
            throw ValidationException::withMessages(['email' => Catalog::current()->message('auth.password_reset.reset.invalid')]);
        }
        $done = Notification::make(Catalog::current()->message('auth.password_reset.reset.done'))->status(Status::Success);
        if ($ended) {
            $done->body(Catalog::current()->message('auth.password_reset.reset.access_ended'));
        }
        $done->send();

        return redirect($this->panel->loginUrl());
    }
}
