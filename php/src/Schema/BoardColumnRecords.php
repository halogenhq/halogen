<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class BoardColumnRecords extends WireObject
{
    public function __construct(
        public int $total,
        public ?string $value,
        public string|Absent $label = Absent::Property,
    ) {}
}
