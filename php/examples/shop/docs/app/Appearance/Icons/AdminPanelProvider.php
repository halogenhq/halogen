<?php

declare(strict_types=1);

namespace Docs\Appearance\Icons;

use Halogen\Navigation\NavigationGroup;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Icon;
use Halogen\Schema\IconAlias;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/branding/icons-1
            ->navigationGroups([
                NavigationGroup::make('Sales')->icon(Icon::ShoppingCart),
                NavigationGroup::make('Catalog')->icon(Icon::Store),
            ])
            ->icon(IconAlias::DashboardNavigationItem, Icon::ChartNoAxesColumn)
            ->icon(IconAlias::TablesSearchField, Icon::TextSearch);
        // #endregion panels/branding/icons-1
    }
}
