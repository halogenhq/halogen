<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Tenancy\BillingProvider;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\RedirectResponse;

/**
 * The Forge has paid.
 *
 * @implements BillingProvider<Publication>
 */
final class Paywall implements BillingProvider
{
    public function billing(Request $request, Model $tenant): RedirectResponse
    {
        return redirect("https://pay.example.com/{$tenant->slug}");
    }

    public function isSubscribed(Model $tenant): bool
    {
        return $tenant->slug === 'forge';
    }
}
