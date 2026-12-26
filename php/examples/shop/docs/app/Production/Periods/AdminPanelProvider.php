<?php

declare(strict_types=1);

namespace Docs\Production\Periods;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region production/personal-data/periods
            ->activityLog()
            ->activityLogRetention(days: 365)
            ->collaborationDrafts()
            ->collaborationDraftRetention(days: 7)
            ->exportsRetention(days: 2);
        // #endregion production/personal-data/periods
    }
}
