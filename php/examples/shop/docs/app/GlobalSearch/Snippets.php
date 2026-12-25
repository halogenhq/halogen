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
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region resources/global-search/10
            ->globalSearchProviders([Handbook::class]);
        // #endregion resources/global-search/10
    }

    public static function palette(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region resources/global-search/11
            ->globalSearchDebounce(300)
            ->globalSearchKeyBindings(
                KeyBinding::make(Key::K)->primary(),
                KeyBinding::make(Key::Slash)->primary(),
            );
        // #endregion resources/global-search/11
    }

    public static function off(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region resources/global-search/off
            ->withoutGlobalSearch();
        // #endregion resources/global-search/off
    }
}
