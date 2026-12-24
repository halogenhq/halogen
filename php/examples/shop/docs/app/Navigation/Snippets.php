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
        // #region panels/navigation/collapsed-group
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->navigationGroups([NavigationGroup::make('Catalog')->icon(Icon::Store)->collapsed()]);
        // #endregion panels/navigation/collapsed-group
    }

    public static function top(): Panel
    {
        // #region panels/navigation/top-navigation
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->resources([OrderResource::class, CustomerResource::class])
            ->topNavigation();
        // #endregion panels/navigation/top-navigation
    }

    public static function withoutTopbar(): Panel
    {
        // #region panels/navigation/without-topbar
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->withoutTopbar();
        // #endregion panels/navigation/without-topbar
    }

    public static function hidden(): Panel
    {
        // #region panels/navigation/without-navigation
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->withoutNavigation();
        // #endregion panels/navigation/without-navigation
    }

    public static function tabs(): Panel
    {
        // #region panels/navigation/clusters-5
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->subNavigationPosition(SubNavigationPosition::Top);
        // #endregion panels/navigation/clusters-5
    }

    public static function placed(): Panel
    {
        // #region panels/navigation/plugin-cluster
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->plugins([LowStock::make()->cluster(CatalogCluster::class)]);
        // #endregion panels/navigation/plugin-cluster
    }

    public static function plain(): Panel
    {
        // #region panels/navigation/breadcrumbs-1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->withoutBreadcrumbs();
        // #endregion panels/navigation/breadcrumbs-1
    }

    public static function userMenu(): Panel
    {
        // #region panels/navigation/user-menu-position
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->userMenuPosition(UserMenuPosition::Sidebar);
        // #endregion panels/navigation/user-menu-position
    }

    public static function identity(): Panel
    {
        // #region panels/navigation/user-menu-3
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->userNameUsing(fn (User $user): string => "{$user->name} ({$user->role->name})")
            ->userAvatarUsing(fn (User $user): string => "/avatars/{$user->id}.png");
        // #endregion panels/navigation/user-menu-3
    }
}
