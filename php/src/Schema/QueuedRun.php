<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class QueuedRun extends WireObject
{
    public function __construct(
        public string $id,
        public bool $isCancelled,
        public bool $isWaiting,
        public string $label,
        public int $records,
        public string|Absent $cancelUrl = Absent::Property,
        public Notification|Absent $notification = Absent::Property,
        public int|Absent $progress = Absent::Property,
        public string|Absent $workerCommand = Absent::Property,
    ) {}
}
