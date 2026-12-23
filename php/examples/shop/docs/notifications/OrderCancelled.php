<?php

declare(strict_types=1);

namespace App\Notifications;

// #region panels/notifications/database-8
use App\Models\Order;
use App\Models\User;
use Halogen\Notification as Message;
use Halogen\Schema\Status;
use Illuminate\Notifications\Messages\MailMessage;
use Illuminate\Notifications\Notification;

final class OrderCancelled extends Notification
{
    public function __construct(private readonly Order $order) {}

    /** @return list<string> */
    public function via(User $user): array
    {
        return ['mail', 'database'];
    }

    public function toMail(User $user): MailMessage
    {
        return (new MailMessage)->line("Order #{$this->order->number} was cancelled.");
    }

    public function databaseType(User $user): string
    {
        return Message::TYPE;
    }

    /** @return array<string, mixed> */
    public function toDatabase(User $user): array
    {
        return Message::make("Order #{$this->order->number} was cancelled")
            ->status(Status::Danger)
            ->toArray();
    }
}
// #endregion panels/notifications/database-8
