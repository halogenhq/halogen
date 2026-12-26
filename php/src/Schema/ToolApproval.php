<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolApproval extends WireObject
{
    public function __construct(
        public string $id,
        public bool|Absent $approved = Absent::Property,
        public Proposal|Absent $descriptor = Absent::Property,
        public string|Absent $reason = Absent::Property,
    ) {}
}
