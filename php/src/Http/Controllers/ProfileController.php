<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountDeletion;
use Halogen\Accounts\PasswordConfirmation;
use Halogen\Accounts\PasswordResets;
use Halogen\Events\PasswordChanged;
use Halogen\Http\Catalog;
use Halogen\Http\CurrentPassword;
use Halogen\Http\PanelGuard;
use Halogen\Http\PanelValidator;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\Status;
use Halogen\Support\Dispatch;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Hashing\Hasher;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;
use Illuminate\Validation\Rules\Password;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;

/**
 * What the profile page offers under its form.
 *
 * @internal
 */
final readonly class ProfileController
{
    public function __construct(private PanelDefinition $panel, private PanelGuard $guard) {}

    public function updatePassword(Request $request, PanelValidator $validator, CurrentPassword $current, Hasher $hasher): RedirectResponse
    {
        abort_unless($this->panel->accounts->hasPasswordLogin, 404);
        $catalog = Catalog::current();
        $names = ['current_password', 'password'];
        /** @var array{current_password: string, password: string} $passwords */
        $passwords = $validator->make($request->request->all(), [
            'current_password' => 'required|string',
            'password' => ['bail', 'required', 'string', 'confirmed', Password::defaults()],
        ], attributes: array_combine($names, array_map(fn (string $name): string => Str::lcfirst($catalog->message("auth.profile.password.fields.{$name}")), $names)))->validate();
        if (! $current->isCurrent($passwords['current_password'])) {
            throw ValidationException::withMessages(['current_password' => $catalog->message('validation.current_password')]);
        }
        PasswordResets::write(Auth::user() ?? throw new AuthorizationException, $hasher->make($passwords['password']));
        // Gives this device's own remember cookie the new password's hash.
        $this->guard->guard()->logoutOtherDevices($passwords['password']);
        $request->session()->regenerate();
        Dispatch::event(new PasswordChanged($this->panel->id, Auth::id(), $request->ip()));
        Notification::make($catalog->message('auth.profile.password.updated'))->status(Status::Success)->send();

        return redirect()->back(fallback: $this->panel->url());
    }

    public function destroy(Request $request, AccountDeletion $deletion, PasswordConfirmation $confirmation): RedirectResponse
    {
        $user = Auth::user() ?? throw new AuthorizationException;
        $denial = $deletion->denial($user);
        if ($denial !== null) {
            throw new AuthorizationException($denial);
        }
        $confirmation->check($request, ['delete_account' => '1']);
        $deletion->delete($user);
        // `logout()` would write the row that is gone.
        $this->guard->guard()->logoutCurrentDevice();
        $request->session()->invalidate();
        $request->session()->regenerateToken();
        Inertia::clearHistory();
        Notification::make(Catalog::current()->message('auth.account_deletion.deleted'))->status(Status::Success)->send();

        return redirect($this->panel->loginUrl(), 303);
    }
}
