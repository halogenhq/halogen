<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\PanelGuard;
use Halogen\PanelDefinition;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;

/** @internal */
final class LogoutController
{
    public function __invoke(Request $request, PanelGuard $guard, PanelDefinition $panel): RedirectResponse
    {
        $guard->guard()->logout();
        $request->session()->invalidate();
        $request->session()->regenerateToken();
        // The browser's history keeps the pages of the user before.
        Inertia::clearHistory();

        return redirect($panel->url('login'));
    }
}
