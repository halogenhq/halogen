<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Tenancy\Membership;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Http\RedirectResponse;
use Illuminate\Support\Facades\Auth;

/**
 * Leads from the panel's own path to the user's tenant.
 *
 * @internal
 */
final class HomeController
{
    public function __invoke(PanelDefinition $panel, Membership $membership): RedirectResponse
    {
        $user = Auth::user();
        $tenant = $user === null ? null : $membership->home($user);
        if ($tenant === null) {
            throw new AuthorizationException(Catalog::current()->message('tenancy.waiting'));
        }

        return redirect()->route("halogen.{$panel->id}.dashboard", ['tenant' => $tenant]);
    }
}
