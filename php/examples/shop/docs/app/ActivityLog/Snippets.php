<?php

declare(strict_types=1);

namespace Docs\ActivityLog;

use App\Models\User;
use Halogen\ActivityLog\ActivityLog;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\Icon;

final class Snippets
{
    public static function log(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region resources/activity-log/2
            ->activityLog()
            ->activityLogPageFor('view-activity')
            ->activityLogRetention(days: 365);
        // #endregion resources/activity-log/2
    }

    public static function page(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region resources/activity-log/4
            ->activityLog()
            ->activityLogPageFor('view-activity')
            ->navigationItems([
                NavigationItem::make('Activity')
                    ->urlUsing(fn (): string => ActivityLog::url())
                    ->icon(Icon::Activity)
                    ->group('Sales')
                    ->sort(3)
                    ->visibleFor('view-activity'),
            ]);
        // #endregion resources/activity-log/4
    }

    public static function export(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region resources/activity-log/export
            ->activityLog()
            ->activityLogPageFor('view-activity')
            ->activityLogExportFor('export-activity');
        // #endregion resources/activity-log/export
    }

    public static function own(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region resources/activity-log/6
            ->activityLog()
            ->activityLogPageFor('view-activity')
            ->navigationItems([
                NavigationItem::make('My changes')
                    ->urlUsing(fn (User $user): string => ActivityLog::url($user))
                    ->icon(Icon::ScrollText)
                    ->visibleFor('view-activity'),
            ]);
        // #endregion resources/activity-log/6
    }
}
