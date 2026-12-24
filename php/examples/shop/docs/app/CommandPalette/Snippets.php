<?php

declare(strict_types=1);

namespace Docs\CommandPalette;

use App\Admin\OrderResource;
use Halogen\Action\Key;
use Halogen\Action\KeyBinding;
use Halogen\Panel;
use Halogen\React\React;

final class Snippets
{
    public static function keys(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/command-palette/1
            ->resources([OrderResource::class])
            ->globalSearchKeyBindings(KeyBinding::make(Key::K)->primary(), KeyBinding::make(Key::Slash))
            ->globalSearchDebounce(300);
        // #endregion panels/command-palette/1
    }

    public static function off(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/command-palette/without-search
            ->withoutGlobalSearch();
        // #endregion panels/command-palette/without-search
    }
}
