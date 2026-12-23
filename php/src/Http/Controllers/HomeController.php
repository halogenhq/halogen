<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Http\Catalog;
use Halogen\Http\ResourceAccess;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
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
    public function __invoke(PanelDefinition $panel, Membership $membership, PanelResources $resources, ResourceAccess $access): RedirectResponse
    {
        $user = Auth::user();
        $tenant = $user === null ? null : $membership->home($user);
        $registration = $tenant === null && $panel->tenancy->registration !== null ? $resources->get($panel->tenancy->registration) : null;
        if ($registration !== null && $access->allows($registration, 'viewAny')) {
            return redirect($resources->url($registration, 'index'));
        }
        if ($tenant === null) {
            throw new AuthorizationException(Catalog::current()->message('tenancy.waiting'));
        }

        return redirect($panel->tenantUrl($tenant));
    }
}
