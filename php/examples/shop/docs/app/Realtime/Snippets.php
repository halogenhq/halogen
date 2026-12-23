<?php

declare(strict_types=1);

namespace Docs\Realtime;

use App\Models\Order;
use App\Models\User;
use Halogen\Notification;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\Status;

final class Snippets
{
    public static function broadcasting(): Panel
    {
        // #region panels/realtime/1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->broadcasting();
        // #endregion panels/realtime/1
    }

    public static function identities(): Panel
    {
        // #region panels/realtime/presence-1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->broadcasting()
            ->userNameUsing(fn (User $user): string => "{$user->name} ({$user->role->name})")
            ->userAvatarUsing(fn (User $user): string => "/avatars/{$user->id}.png");
        // #endregion panels/realtime/presence-1
    }

    public static function tellShipped(Order $order, User $admin): void
    {
        // #region panels/realtime/set-up-5
        Notification::make("Order #{$order->number} shipped")
            ->status(Status::Success)
            ->broadcast($admin);
        // #endregion panels/realtime/set-up-5
    }
}
