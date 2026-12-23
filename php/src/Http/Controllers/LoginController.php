<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\Catalog;
use Halogen\Http\LoginThrottle;
use Halogen\Http\PanelGuard;
use Halogen\Http\PanelValidator;
use Halogen\PanelDefinition;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\Checkbox;
use Halogen\Schema\FieldBase;
use Halogen\Schema\Form;
use Halogen\Schema\Map;
use Halogen\Schema\PageComponent;
use Halogen\Schema\TextInput;
use Halogen\Schema\TextInputType;
use Illuminate\Auth\Events\Lockout;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

/** @internal */
final class LoginController
{
    public function show(PanelDefinition $panel): Response
    {
        $catalog = Catalog::current();

        return Inertia::render(PageComponent::AuthLogin->value, [
            'url' => $panel->url('login'),
            'form' => new Form(new Map(['default' => 1]), [
                new TextInput(
                    new FieldBase($catalog->message('auth.login.fields.email'), 'email', required: true, autofocus: true),
                    autocomplete: Autocomplete::Username,
                    type: TextInputType::Email,
                ),
                new TextInput(
                    new FieldBase($catalog->message('auth.login.fields.password'), 'password', required: true),
                    autocomplete: Autocomplete::CurrentPassword,
                    type: TextInputType::Password,
                ),
                new Checkbox(new FieldBase($catalog->message('auth.login.fields.remember'), 'remember', required: false)),
            ]),
        ]);
    }

    public function store(Request $request, PanelDefinition $panel, PanelGuard $guard, LoginThrottle $throttle, PanelValidator $validator): RedirectResponse
    {
        $catalog = Catalog::current();
        $validator->make(
            $request->only(['email', 'password', 'remember']),
            ['email' => 'required|string', 'password' => 'required|string', 'remember' => 'boolean'],
            attributes: array_map(Str::lcfirst(...), [
                'email' => $catalog->message('auth.login.fields.email'),
                'password' => $catalog->message('auth.login.fields.password'),
                'remember' => $catalog->message('auth.login.fields.remember'),
            ]),
        )->validate();
        $login = $request->string('email')->trim()->value();

        $wait = $throttle->attempt($request, $login);
        if ($wait !== null) {
            event(new Lockout($request));
            throw ValidationException::withMessages(['email' => $catalog->choice('auth.throttled', $wait)]);
        }
        if (! $guard->login($login, $request->string('password')->value(), $request->boolean('remember'))) {
            throw ValidationException::withMessages(['email' => $catalog->message('auth.login.failed')]);
        }
        $throttle->forgive($request, $login);

        return redirect($this->intended($request, $panel));
    }

    // Laravel keeps one intended page for the whole application, and another part's isn't a page of the panel.
    private function intended(Request $request, PanelDefinition $panel): string
    {
        $intended = $request->session()->pull('url.intended');
        $isOwn = is_string($intended) && Str::startsWith(Str::before($intended, '?').'/', rtrim($panel->url(), '/').'/');

        return $isOwn ? $intended : $panel->url();
    }
}
