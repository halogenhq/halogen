<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RevealedValues extends WireObject
{
    /** @param  list<RevealedValue>  $values */
    public function __construct(
        public string $title,
        public array $values,
        public string|Absent $description = Absent::Property,
    ) {}
}
