<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolCallRecord extends WireObject
{
    /** @param  Map<mixed>  $input */
    public function __construct(
        public Map $input,
        public mixed $result,
        public string $toolName,
    ) {}
}
