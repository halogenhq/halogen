<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolApprovalRequestChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'tool-approval-request'];

    public function __construct(
        public Proposal $approvalDescriptor,
        public string $approvalId,
        public string $toolCallId,
    ) {}
}
