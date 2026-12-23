<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\Impersonation;
use Halogen\Http\PanelGuard;
use Halogen\PanelDefinition;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;

/** @internal */
final class LogoutController
{
    public function __invoke(Request $request, PanelGuard $guard, PanelDefinition $panel, Impersonation $impersonation): RedirectResponse
    {
        // A logout renews the user's remember token, which would end the other user's own sessions.
        $impersonation->isActive($request) ? $guard->guard()->logoutCurrentDevice() : $guard->guard()->logout();
        $request->session()->invalidate();
        $request->session()->regenerateToken();
        // The browser's history keeps the pages of the user before.
        Inertia::clearHistory();

        return redirect($panel->loginUrl());
    }
}
