<?php

declare(strict_types=1);

namespace Docs\Appearance\Drawings;

use Halogen\Icons\IconSet;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\IconAlias;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/icons-2
            ->iconSet(
                IconSet::make('shop-icons', resource_path('icons.json'))
                    ->icon(IconAlias::DashboardNavigationItem, new CustomIcon('shop-icons-mark')),
            );
        // #endregion panels/branding/icons-2
    }
}
