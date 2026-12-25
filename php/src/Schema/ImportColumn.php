<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ImportColumn extends WireObject
{
    /** @param  list<string>|Absent  $guesses */
    public function __construct(
        public string $label,
        public string $name,
        public string|Absent $example = Absent::Property,
        public array|Absent $guesses = Absent::Property,
        public bool|Absent $requiredMapping = Absent::Property,
    ) {}
}
