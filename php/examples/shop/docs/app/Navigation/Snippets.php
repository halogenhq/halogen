<?php

declare(strict_types=1);

namespace Docs\Navigation;

use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Models\User;
use Docs\Navigation\Cluster\CatalogCluster;
use Docs\Plugins\LowStock\LowStock;
use Halogen\Navigation\NavigationGroup;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\Icon;
use Halogen\Schema\SubNavigationPosition;
use Halogen\Schema\UserMenuPosition;

final class Snippets
{
    public static function collapsed(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/collapsed-group
            ->navigationGroups([NavigationGroup::make('Catalog')->icon(Icon::Store)->collapsed()]);
        // #endregion panels/navigation/collapsed-group
    }

    public static function top(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/top-navigation
            ->resources([OrderResource::class, CustomerResource::class])
            ->topNavigation();
        // #endregion panels/navigation/top-navigation
    }

    public static function withoutTopbar(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/without-topbar
            ->withoutTopbar();
        // #endregion panels/navigation/without-topbar
    }

    public static function hidden(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/without-navigation
            ->withoutNavigation();
        // #endregion panels/navigation/without-navigation
    }

    public static function tabs(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/clusters-5
            ->subNavigationPosition(SubNavigationPosition::Top);
        // #endregion panels/navigation/clusters-5
    }

    public static function placed(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/plugin-cluster
            ->plugins([LowStock::make()->cluster(CatalogCluster::class)]);
        // #endregion panels/navigation/plugin-cluster
    }

    public static function plain(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/breadcrumbs-1
            ->withoutBreadcrumbs();
        // #endregion panels/navigation/breadcrumbs-1
    }

    public static function userMenu(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/user-menu-position
            ->userMenuPosition(UserMenuPosition::Sidebar);
        // #endregion panels/navigation/user-menu-position
    }

    public static function identity(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/user-menu-3
            ->userNameUsing(fn (User $user): string => "{$user->name} ({$user->role->name})")
            ->userAvatarUsing(fn (User $user): string => "/avatars/{$user->id}.png");
        // #endregion panels/navigation/user-menu-3
    }
}
