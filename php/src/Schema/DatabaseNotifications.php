<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DatabaseNotifications extends WireObject
{
    public function __construct(
        public int|Absent $pollingInterval = Absent::Property,
        public DatabaseNotificationsPosition|Absent $position = Absent::Property,
    ) {}
}
