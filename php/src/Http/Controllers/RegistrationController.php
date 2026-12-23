<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountForm;
use Halogen\Accounts\AccountThrottle;
use Halogen\Accounts\EmailVerification;
use Halogen\Accounts\LoginFlow;
use Halogen\Accounts\NewPasswordFields;
use Halogen\Accounts\Registration;
use Halogen\Action\Input;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Illuminate\Auth\Events\Registered;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Hashing\Hasher;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

/** @internal */
final readonly class RegistrationController
{
    private const int PER_MINUTE = 2;

    public function __construct(private PanelDefinition $panel, private AccountForm $form, private NewPasswordFields $passwords) {}

    public function create(): Response
    {
        return Inertia::render(PageComponent::AuthRegister->value, [
            'form' => $this->passwords->below($this->form->schema($this->form->page($this->panel->accounts->registration))),
            'loginUrl' => $this->panel->loginUrl(),
            'url' => $this->panel->url('register'),
        ]);
    }

    public function store(Request $request, AccountThrottle $throttle, Hasher $hasher, LoginFlow $flow, EmailVerification $verification): RedirectResponse
    {
        $throttle->attempt($request, 'register', self::PER_MINUTE, isByLogin: true, field: $this->panel->accounts->loginField);
        /** @var Registration<Input> $page */
        $page = $this->form->page($this->panel->accounts->registration);
        $sent = $request->request->all();
        // Each refuses its own fields, and the user reads both at once.
        $errors = [];
        $data = self::caught(fn () => $this->form->data($page, $sent), $errors);
        $password = self::caught(fn (): string => $this->passwords->validated($sent), $errors);
        if ($data === null || $password === null) {
            throw ValidationException::withMessages($errors);
        }
        $page->authenticate($request, $data);
        $user = DB::transaction(fn (): Authenticatable => $page->register($data, $hasher->make($password)));
        event(new Registered($user));
        $flow->logIn($request, $user);
        if (! $verification->holds($user)) {
            return redirect($this->panel->url());
        }
        $verification->send($user);

        return redirect($verification->promptUrl());
    }

    /**
     * @template TValue
     *
     * @param  callable(): TValue  $of
     * @param  array<string, list<string>>  $errors
     * @return TValue|null
     *
     * @param-out array<string, list<string>> $errors
     */
    private static function caught(callable $of, array &$errors): mixed
    {
        try {
            return $of();
        } catch (ValidationException $invalid) {
            /** @var array<string, list<string>> $found */
            $found = $invalid->errors();
            $errors = [...$errors, ...$found];

            return null;
        }
    }
}
