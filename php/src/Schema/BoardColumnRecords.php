<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class BoardColumnRecords extends WireObject
{
    public function __construct(
        public ?string $value,
        public int $total,
        public string|Absent $label = Absent::Property,
    ) {}
}
