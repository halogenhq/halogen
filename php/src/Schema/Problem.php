<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Problem extends WireObject
{
    /** @param  list<ProblemError>|Absent  $errors */
    public function __construct(
        public string $title,
        public int $status,
        public string|Absent $detail = Absent::Property,
        public array|Absent $errors = Absent::Property,
        public ResourceRecord|Absent $record = Absent::Property,
    ) {}
}
