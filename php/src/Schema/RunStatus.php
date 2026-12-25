<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RunStatus extends WireObject
{
    /** @param  list<RecordOutcome>|Absent  $records */
    public function __construct(
        public string $action,
        public string $id,
        public int $progress,
        public RunState $status,
        public array|Absent $records = Absent::Property,
    ) {}
}
