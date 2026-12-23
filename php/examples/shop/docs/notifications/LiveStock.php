<?php

declare(strict_types=1);

namespace App\Notifications;

use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;

final class LiveStock
{
    // #region panels/notifications/broadcast-2
    /** Tells the admin that a product has five units or fewer left, at once and in their bell. */
    public static function low(User $admin, Product $product): void
    {
        $low = Notification::make("{$product->name} is running low")
            ->body("{$product->stock} left in stock.")
            ->status(Status::Warning)
            ->icon(Icon::Package)
            ->actions([
                NotificationAction::make('Restock')->url(ProductResource::editUrl($product))->markAsRead(),
            ]);

        $low->sendToDatabase($admin);
        $low->broadcast($admin);
    }
    // #endregion panels/notifications/broadcast-2

    // #region panels/notifications/broadcast-4
    /** Tells every admin who has the panel open that a product sold out. */
    public static function soldOut(Product $product): void
    {
        Notification::make("{$product->name} sold out")
            ->status(Status::Danger)
            ->broadcast(User::query()->where('role', Role::Admin)->get());
    }
    // #endregion panels/notifications/broadcast-4
}
