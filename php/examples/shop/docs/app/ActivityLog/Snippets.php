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
        // #region resources/activity-log/2
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->activityLog()
            ->activityLogPageFor('view-activity')
            ->activityLogRetention(days: 365);
        // #endregion resources/activity-log/2
    }

    public static function page(): Panel
    {
        // #region resources/activity-log/4
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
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

    public static function own(): Panel
    {
        // #region resources/activity-log/6
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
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
