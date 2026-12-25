<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolInputAvailableChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['dynamic' => true, 'type' => 'tool-input-available'];

    /** @param  Map<mixed>  $input */
    public function __construct(
        public Map $input,
        public string $toolCallId,
        public string $toolName,
        public string|Absent $title = Absent::Property,
    ) {}
}
