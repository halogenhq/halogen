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

final class StockAlerts
{
    // #region panels/notifications/database-4
    public static function lowStock(User $admin, Product $product): void
    {
        Notification::make("{$product->name} is running low")
            ->body("{$product->stock} left in stock.")
            ->status(Status::Warning)
            ->icon(Icon::Package)
            ->actions([
                NotificationAction::make('Restock')->url(ProductResource::editUrl($product))->markAsRead(),
            ])
            ->sendToDatabase($admin);
    }
    // #endregion panels/notifications/database-4

    // #region panels/notifications/queue-to-database
    public static function soldOut(Product $product): void
    {
        Notification::make("{$product->name} sold out")
            ->status(Status::Danger)
            ->queueToDatabase(User::query()->where('role', Role::Admin)->get());
    }
    // #endregion panels/notifications/queue-to-database
}
