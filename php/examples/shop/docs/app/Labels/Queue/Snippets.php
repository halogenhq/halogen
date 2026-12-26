<?php

declare(strict_types=1);

namespace Docs\Labels\Queue;

use Halogen\Panel;
use Halogen\React\React;

final class Snippets
{
    public static function queue(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region resources/labels-and-urls/8
            ->resources([OrderResource::class, PackingQueue::class]);
        // #endregion resources/labels-and-urls/8
    }
}
