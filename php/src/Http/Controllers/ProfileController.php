<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountDeletion;
use Halogen\Accounts\Devices;
use Halogen\Accounts\Impersonation;
use Halogen\Accounts\PasswordConfirmation;
use Halogen\Accounts\PasswordResets;
use Halogen\Discussions\Mutes;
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

    public function updatePassword(Request $request, PanelValidator $validator, CurrentPassword $current, Hasher $hasher, Devices $devices): RedirectResponse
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
        $user = Auth::user() ?? throw new AuthorizationException;
        PasswordResets::write($user, $hasher->make($passwords['password']));
        // Gives this device's own remember cookie the new password's hash.
        $this->guard->guard()->logoutOtherDevices($passwords['password']);
        $request->session()->regenerate(destroy: true);
        $devices->forgetOthers($request, $user);
        Dispatch::event(new PasswordChanged($this->panel->id, Auth::id(), $request->ip()));
        Notification::make($catalog->message('auth.profile.password.updated'))->status(Status::Success)->send();

        return redirect()->back(fallback: $this->panel->url());
    }

    public function logOutOtherDevices(Request $request, PanelValidator $validator, CurrentPassword $current, PasswordConfirmation $passwords, Impersonation $impersonation, Devices $devices): RedirectResponse
    {
        $user = Auth::user() ?? throw new AuthorizationException;
        $catalog = Catalog::current();
        if ($impersonation->isActive($request)) {
            throw new AuthorizationException($catalog->message('auth.devices.impersonating'));
        }
        abort_unless($passwords->hasPassword($user), 404);
        /** @var array{password: string} $input */
        $input = $validator->make($request->request->all(), ['password' => 'required|string'], attributes: ['password' => Str::lcfirst($catalog->message('auth.profile.password.fields.current_password'))])->validate();
        if (! $current->isCurrent($input['password'])) {
            throw ValidationException::withMessages(['password' => $catalog->message('validation.current_password')]);
        }
        $devices->logOutOthers($request, $user, $input['password']);
        Notification::make($catalog->message('auth.devices.logged_out'))->status(Status::Success)->send();

        return redirect()->back(fallback: $this->panel->url());
    }

    public function updateDiscussionMail(Request $request, PanelValidator $validator, Mutes $mutes): RedirectResponse
    {
        $user = Auth::user() ?? throw new AuthorizationException;
        $validator->make($request->request->all(), ['enabled' => 'required|boolean'])->validate();
        $request->boolean('enabled') ? $mutes->unmute($user) : $mutes->mute($user);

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
