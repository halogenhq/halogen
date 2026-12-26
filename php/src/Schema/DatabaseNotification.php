<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DatabaseNotification extends WireObject
{
    public function __construct(
        public string $createdAt,
        public string $id,
        public Notification $notification,
        public string|Absent $readAt = Absent::Property,
    ) {}
}
