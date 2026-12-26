<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RecordGroup extends WireObject
{
    /** @param  Map<mixed>|Absent  $summaries */
    public function __construct(
        public int $count,
        public ?string $key,
        public int $start,
        public ?string $title,
        public Map|Absent $summaries = Absent::Property,
    ) {}
}
