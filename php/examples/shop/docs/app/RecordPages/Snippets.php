<?php

declare(strict_types=1);

namespace Docs\RecordPages;

use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\SubNavigationPosition;

final class Snippets
{
    public static function top(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region resources/record-pages/5
            ->subNavigationPosition(SubNavigationPosition::Top);
        // #endregion resources/record-pages/5
    }
}
