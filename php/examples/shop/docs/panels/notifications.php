<?php

declare(strict_types=1);

use Halogen\Form\Markdown;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;

return [
    'panels/notifications/reference-1' => function (): Notification {
        // #region panels/notifications/reference-1
        return Notification::make('Saved.');
        // #endregion panels/notifications/reference-1
    },
    'panels/notifications/reference-2' => function (): Notification {
        // #region panels/notifications/reference-2
        return Notification::make('Order #10263 shipped.')->status(Status::Success);
        // #endregion panels/notifications/reference-2
    },
    'panels/notifications/reference-3' => function (): Notification {
        // #region panels/notifications/reference-3
        return Notification::make('Pulse Sport Earbuds is out of stock')->status(Status::Warning);
        // #endregion panels/notifications/reference-3
    },
    'panels/notifications/reference-4' => function (): Notification {
        // #region panels/notifications/reference-4
        return Notification::make('Order #10263 could not be shipped')->status(Status::Danger);
        // #endregion panels/notifications/reference-4
    },
    'panels/notifications/reference-5' => function (): Notification {
        // #region panels/notifications/reference-5
        return Notification::make('Stock received')->body('Added 20 units of Pulse Sport Earbuds.');
        // #endregion panels/notifications/reference-5
    },
    'panels/notifications/reference-6' => function (): Notification {
        // #region panels/notifications/reference-6
        return Notification::make('Gift order')
            ->body(Markdown::make('Order **#10263** asks for gift wrap.'))
            ->color(Color::Info);
        // #endregion panels/notifications/reference-6
    },
    'panels/notifications/reference-8' => function (): Notification {
        // #region panels/notifications/reference-8
        return Notification::make('Order #10263 shipped')->icon(Icon::Truck)->iconColor(Color::Primary);
        // #endregion panels/notifications/reference-8
    },
    'panels/notifications/reference-13' => function (): Notification {
        // #region panels/notifications/reference-13
        return Notification::make('Saved.')->duration(10);
        // #endregion panels/notifications/reference-13
    },
    'panels/notifications/reference-12' => function (): Notification {
        // #region panels/notifications/reference-12
        return Notification::make('Price list ready')
            ->status(Status::Success)
            ->persistent()
            ->actions([NotificationAction::make('Download')->url('/admin/price-list.csv')]);
        // #endregion panels/notifications/reference-12
    },
    'panels/notifications/reference-9' => function (): Notification {
        // #region panels/notifications/reference-9
        return Notification::make('Order #10263 created')
            ->status(Status::Success)
            ->actions([
                NotificationAction::make('View order')->url('/admin/orders/10263'),
                NotificationAction::make('Dismiss')->button()->close(),
            ]);
        // #endregion panels/notifications/reference-9
    },
    'panels/notifications/action-looks' => function (): Notification {
        // #region panels/notifications/action-looks
        return Notification::make('Order #10263 was cancelled')->actions([
            NotificationAction::make('Refund')->url('/admin/orders/10263/edit')->button(),
            NotificationAction::make('Print')
                ->url('/admin/orders/10263/print')
                ->openUrlInNewTab()
                ->icon(Icon::Printer)
                ->iconButton()
                ->color(Color::Primary)
                ->tooltip('Print the order'),
        ]);
        // #endregion panels/notifications/action-looks
    },
    'panels/notifications/database-5' => function (): Notification {
        // #region panels/notifications/database-5
        return Notification::make('Pulse Sport Earbuds is running low')
            ->body('5 left in stock.')
            ->status(Status::Warning)
            ->icon(Icon::Package)
            ->actions([
                NotificationAction::make('Restock')->url('/admin/products/pulse-sport-earbuds/edit')->markAsRead(),
            ]);
        // #endregion panels/notifications/database-5
    },
    'panels/notifications/mark-actions' => function (): Notification {
        // #region panels/notifications/mark-actions
        return Notification::make('Order #10263 needs a second look')->actions([
            NotificationAction::make('Open order')->url('/admin/orders/10263')->markAsRead(),
            NotificationAction::make('Later')->markAsUnread()->close(),
        ]);
        // #endregion panels/notifications/mark-actions
    },
];
