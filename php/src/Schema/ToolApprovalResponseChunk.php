<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolApprovalResponseChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'tool-approval-response'];

    public function __construct(
        public string $approvalId,
        public bool $approved,
        public string|Absent $reason = Absent::Property,
    ) {}
}
