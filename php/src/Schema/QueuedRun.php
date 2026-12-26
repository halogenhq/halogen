<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class QueuedRun extends WireObject
{
    public function __construct(
        public string $cancelUrl,
        public string $id,
        public bool $isCancelled,
        public bool $isFinished,
        public string $label,
        public int $progress,
        public int $records,
        public string|Absent $retryUrl = Absent::Property,
    ) {}
}
