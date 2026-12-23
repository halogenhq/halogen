<?php

declare(strict_types=1);

namespace Docs\Tenancy\Billing;

// #region users-and-access/tenant-pages/billing-1
use App\Models\Store;
use App\Models\Subscription;
use Halogen\Tenancy\BillingProvider;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;

/** @implements BillingProvider<Store> */
final class Subscriptions implements BillingProvider
{
    public function billing(Request $request, Model $store): RedirectResponse
    {
        return redirect()->away("https://billing.example.com/portal/{$store->slug}");
    }

    public function isSubscribed(Model $store): bool
    {
        return Subscription::query()->whereBelongsTo($store)->where('ends_at', '>', now())->exists();
    }
}
// #endregion users-and-access/tenant-pages/billing-1
