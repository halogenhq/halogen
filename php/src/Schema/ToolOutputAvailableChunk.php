<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolOutputAvailableChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'tool-output-available'];

    public function __construct(
        public ToolOutput $output,
        public string $toolCallId,
    ) {}
}
