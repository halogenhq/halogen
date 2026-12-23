<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\PanelDefinition;
use Halogen\Tenancy\BillingProvider;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Tenant;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final class TenantBillingController
{
    public function __invoke(Request $request, PanelDefinition $panel, CurrentTenant $current, Container $container): Response
    {
        $tenant = $current->get();
        abort_if($tenant === null || $panel->tenancy->billing === null, 404);
        /** @var BillingProvider<Model&Tenant> $provider */
        $provider = $container->make($panel->tenancy->billing);

        return $provider->billing($request, $tenant);
    }
}
