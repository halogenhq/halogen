<?php

declare(strict_types=1);

namespace Docs\GlobalSearch;

use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Panel;
use Halogen\React\React;

final class Snippets
{
    public static function handbook(): Panel
    {
        // #region resources/global-search/10
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->globalSearchProviders([Handbook::class]);
        // #endregion resources/global-search/10
    }

    public static function palette(): Panel
    {
        // #region resources/global-search/11
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->globalSearchDebounce(300)
            ->globalSearchKeyBindings(
                KeyBinding::make(Key::K)->primary(),
                KeyBinding::make(Key::Slash)->primary(),
            );
        // #endregion resources/global-search/11
    }

    public static function off(): Panel
    {
        // #region resources/global-search/off
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->withoutGlobalSearch();
        // #endregion resources/global-search/off
    }
}
