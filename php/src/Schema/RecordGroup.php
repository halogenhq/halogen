<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class RecordGroup extends WireObject
{
    /** @param Map<mixed>|Absent $summaries */
    public function __construct(
        public ?string $key,
        public ?string $title,
        public int $start,
        public int $count,
        public Map|Absent $summaries = Absent::Property,
    ) {}
}
