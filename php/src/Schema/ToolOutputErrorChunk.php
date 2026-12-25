<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolOutputErrorChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'tool-output-error'];

    public function __construct(
        public string $errorText,
        public string $toolCallId,
    ) {}
}
