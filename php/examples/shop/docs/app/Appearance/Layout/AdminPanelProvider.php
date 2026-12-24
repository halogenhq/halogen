<?php

declare(strict_types=1);

namespace Docs\Appearance\Layout;

use Halogen\Navigation\Sidebar;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\ScreenSize;
use Halogen\Schema\Width;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/branding/layout-1
            ->maxContentWidth(Width::SixXl)
            ->simplePageMaxContentWidth(Width::Md)
            ->sidebar(Sidebar::make()->width('18rem')->breakpoint(ScreenSize::Md));
        // #endregion panels/branding/layout-1
    }
}
