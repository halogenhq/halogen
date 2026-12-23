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
        // #region resources/record-pages/5
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->subNavigationPosition(SubNavigationPosition::Top);
        // #endregion resources/record-pages/5
    }
}
