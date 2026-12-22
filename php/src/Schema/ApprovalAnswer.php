<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ApprovalAnswer extends WireObject
{
    public function __construct(
        public bool $approved,
        public string $id,
        public string|Absent $reason = Absent::Property,
    ) {}
}
