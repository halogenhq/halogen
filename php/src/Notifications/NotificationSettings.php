<?php

declare(strict_types=1);

namespace Halogen\Notifications;

use Halogen\Schema\Absent;
use Halogen\Schema\DatabaseNotifications;
use Halogen\Schema\DatabaseNotificationsPosition;
use Halogen\Schema\NotificationsPosition;

/** @internal */
final class NotificationSettings
{
    public bool $isStored = false;

    /** @var positive-int|null In seconds. */
    public ?int $pollingInterval = 30;

    public ?DatabaseNotificationsPosition $bell = null;

    public ?NotificationsPosition $toasts = null;

    public function toSchema(): DatabaseNotifications
    {
        return new DatabaseNotifications(
            pollingInterval: $this->pollingInterval === null ? Absent::Property : $this->pollingInterval * 1000,
            position: $this->bell ?? Absent::Property,
        );
    }
}
