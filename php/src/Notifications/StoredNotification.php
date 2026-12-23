<?php

declare(strict_types=1);

namespace Halogen\Notifications;

use Halogen\Notification as Message;
use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Notifications\Notification;

/** What `Halogen\Notification` hands to Laravel's notifications. A test of yours finds it there. */
final class StoredNotification extends Notification implements ShouldQueue
{
    use Queueable;

    /** @param array<string, mixed> $message */
    public function __construct(public readonly array $message) {}

    /** @return list<string> */
    public function via(object $notifiable): array
    {
        return ['database'];
    }

    public function databaseType(object $notifiable): string
    {
        return Message::TYPE;
    }

    /** @return array<string, mixed> */
    public function toDatabase(object $notifiable): array
    {
        return $this->message;
    }
}
