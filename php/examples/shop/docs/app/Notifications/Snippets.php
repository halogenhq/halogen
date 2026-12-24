<?php

declare(strict_types=1);

namespace Docs\Notifications;

use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\DatabaseNotificationsPosition;
use Halogen\Schema\NotificationsPosition;

final class Snippets
{
    public static function toasts(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/notifications/toasts-3
            ->notificationsPosition(NotificationsPosition::TopCenter);
        // #endregion panels/notifications/toasts-3
    }

    public static function bell(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/notifications/database-3
            ->databaseNotifications();
        // #endregion panels/notifications/database-3
    }

    public static function everyMinute(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/notifications/database-10
            ->databaseNotifications()
            ->databaseNotificationsPollingInterval(60);
        // #endregion panels/notifications/database-10
    }

    public static function withoutPolling(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/notifications/without-polling
            ->databaseNotifications()
            ->withoutDatabaseNotificationsPolling();
        // #endregion panels/notifications/without-polling
    }

    public static function inSidebar(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/notifications/database-11
            ->databaseNotifications()
            ->databaseNotificationsPosition(DatabaseNotificationsPosition::Sidebar);
        // #endregion panels/notifications/database-11
    }
}
