<?php

declare(strict_types=1);

namespace Docs\Tenancy;

use App\Models\Store;
use Docs\Tenancy\Billing\Subscriptions;
use Docs\Tenancy\Pages\EditStoreProfilePage;
use Docs\Tenancy\Pages\RegisterStorePage;
use Halogen\Eloquent\Columns;
use Halogen\Navigation\MenuItem;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\Icon;

final class Snippets
{
    public static function prefixed(): Panel
    {
        // #region users-and-access/tenancy/set-up-3
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class, fn (Columns $store) => $store->slug)
            ->tenantRoutePrefix('store');
        // #endregion users-and-access/tenancy/set-up-3
    }

    public static function logged(): Panel
    {
        // #region users-and-access/tenancy/tenant-middleware
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class)
            ->tenantMiddleware([LogStore::class]);
        // #endregion users-and-access/tenancy/tenant-middleware
    }

    public static function links(): Panel
    {
        // #region users-and-access/tenant-pages/1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class)
            ->tenantMenuItems([
                MenuItem::make('Storefront')
                    ->url('https://shop.example.com')
                    ->openUrlInNewTab()
                    ->icon(Icon::Store),
            ]);
        // #endregion users-and-access/tenant-pages/1
    }

    public static function runs(): Panel
    {
        // #region users-and-access/tenant-pages/menu-action
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class)
            ->tenantMenuItems([MenuItem::action(RefreshStorefront::class)]);
        // #endregion users-and-access/tenant-pages/menu-action
    }

    public static function single(): Panel
    {
        // #region users-and-access/tenant-pages/without-tenant-switcher
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class)
            ->withoutTenantSwitcher();
        // #endregion users-and-access/tenant-pages/without-tenant-switcher
    }

    public static function bare(): Panel
    {
        // #region users-and-access/tenant-pages/without-tenant-menu
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class)
            ->withoutTenantMenu();
        // #endregion users-and-access/tenant-pages/without-tenant-menu
    }

    public static function pages(): Panel
    {
        // #region users-and-access/tenant-pages/6
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class)
            ->tenantRegistration(RegisterStorePage::class)
            ->tenantProfile(EditStoreProfilePage::class);
        // #endregion users-and-access/tenant-pages/6
    }

    public static function hosts(): Panel
    {
        // #region users-and-access/tenant-pages/domains-1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class)
            ->tenantDomain('{tenant}.shop.example.com');
        // #endregion users-and-access/tenant-pages/domains-1
    }

    public static function billed(): Panel
    {
        // #region users-and-access/tenant-pages/billing-page
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class)
            ->tenantBillingProvider(Subscriptions::class);
        // #endregion users-and-access/tenant-pages/billing-page
    }

    public static function billedAt(): Panel
    {
        // #region users-and-access/tenant-pages/billing-slug
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class)
            ->tenantBillingProvider(Subscriptions::class)
            ->tenantBillingRouteSlug('subscription');
        // #endregion users-and-access/tenant-pages/billing-slug
    }

    public static function closed(): Panel
    {
        // #region users-and-access/tenant-pages/billing-2
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->tenant(Store::class)
            ->tenantBillingProvider(Subscriptions::class)
            ->requiresTenantSubscription();
        // #endregion users-and-access/tenant-pages/billing-2
    }
}
