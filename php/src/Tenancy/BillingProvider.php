<?php

declare(strict_types=1);

namespace Halogen\Tenancy;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Who bills the tenants of a panel. Halogen has no payment client of its own.
 *
 * @template TTenant of Model&Tenant
 */
interface BillingProvider
{
    /**
     * Answers the tenant's billing page, such as with a redirect to the payment service.
     *
     * @param  TTenant  $tenant
     */
    public function billing(Request $request, Model $tenant): Response;

    /**
     * Whether the tenant has paid. The panel asks before each page that needs a subscription.
     *
     * @param  TTenant  $tenant
     */
    public function isSubscribed(Model $tenant): bool;
}
