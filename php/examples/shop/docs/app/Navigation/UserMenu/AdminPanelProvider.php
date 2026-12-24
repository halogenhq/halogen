<?php

declare(strict_types=1);

namespace Docs\Navigation\UserMenu;

use Halogen\Navigation\MenuItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Icon;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/navigation/user-menu-1
            ->userMenuItems([
                MenuItem::make('Storefront')->url('https://shop.example.com')->icon(Icon::Store)->openUrlInNewTab(),
                MenuItem::make('Help center')->url('https://help.shop.example.com')->icon(Icon::LifeBuoy)->openUrlInNewTab(),
            ])
            ->userMenuItems([MenuItem::action(CancelUnpaidOrders::class)]);
        // #endregion panels/navigation/user-menu-1
    }
}
