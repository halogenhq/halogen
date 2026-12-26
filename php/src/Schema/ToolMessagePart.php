<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolMessagePart extends WireObject implements ConversationPart
{
    protected const array TAGS = ['type' => 'dynamic-tool'];

    /** @param  Map<mixed>  $input */
    public function __construct(
        public Map $input,
        public ToolCallState $state,
        public string $toolCallId,
        public string $toolName,
        public ToolApproval|Absent $approval = Absent::Property,
        public string|Absent $errorText = Absent::Property,
        public ToolOutput|Absent $output = Absent::Property,
        public string|Absent $title = Absent::Property,
    ) {}
}
