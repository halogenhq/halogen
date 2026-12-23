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

    /** @param array<string, mixed> $shell A panel without a sidebar has the bell in its topbar, and one without a topbar in its sidebar. */
    public function toSchema(array $shell): DatabaseNotifications
    {
        $isInSidebar = isset($shell['withoutTopbar']) || $this->bell === DatabaseNotificationsPosition::Sidebar && ! isset($shell['topNavigation']) && ! isset($shell['withoutNavigation']);

        return new DatabaseNotifications(
            pollingInterval: $this->pollingInterval === null ? Absent::Property : $this->pollingInterval * 1000,
            position: $isInSidebar ? DatabaseNotificationsPosition::Sidebar : Absent::Property,
        );
    }
}
