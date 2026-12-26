<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RecordOutcome extends WireObject
{
    public function __construct(
        public string $key,
        public Outcome $outcome,
        public string|Absent $reason = Absent::Property,
        public string|Absent $title = Absent::Property,
    ) {}
}
