<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolOutputDeniedChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'tool-output-denied'];

    public function __construct(public string $toolCallId) {}
}
