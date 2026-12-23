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
        // #region panels/notifications/toasts-3
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->notificationsPosition(NotificationsPosition::TopCenter);
        // #endregion panels/notifications/toasts-3
    }

    public static function bell(): Panel
    {
        // #region panels/notifications/database-3
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->databaseNotifications();
        // #endregion panels/notifications/database-3
    }

    public static function everyMinute(): Panel
    {
        // #region panels/notifications/database-10
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->databaseNotifications()
            ->databaseNotificationsPollingInterval(60);
        // #endregion panels/notifications/database-10
    }

    public static function withoutPolling(): Panel
    {
        // #region panels/notifications/without-polling
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->databaseNotifications()
            ->withoutDatabaseNotificationsPolling();
        // #endregion panels/notifications/without-polling
    }

    public static function inSidebar(): Panel
    {
        // #region panels/notifications/database-11
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->databaseNotifications()
            ->databaseNotificationsPosition(DatabaseNotificationsPosition::Sidebar);
        // #endregion panels/notifications/database-11
    }

    public static function broadcasting(): Panel
    {
        // #region panels/notifications/broadcast-1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->databaseNotifications()
            ->broadcasting();
        // #endregion panels/notifications/broadcast-1
    }
}
