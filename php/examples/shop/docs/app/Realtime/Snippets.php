<?php

declare(strict_types=1);

namespace Docs\Realtime;

use App\Models\User;
use Halogen\Panel;
use Halogen\React\React;

final class Snippets
{
    public static function live(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/realtime/1
            ->broadcasting();
        // #endregion panels/realtime/1
    }

    public static function stored(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/notifications/broadcast-1
            ->databaseNotifications()
            ->broadcasting();
        // #endregion panels/notifications/broadcast-1
    }

    public static function identity(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region panels/realtime/presence-1
            ->broadcasting()
            ->userNameUsing(fn (User $user): string => "{$user->name} ({$user->role->name})")
            ->userAvatarUsing(fn (User $user): string => "/avatars/{$user->id}.png");
        // #endregion panels/realtime/presence-1
    }
}
