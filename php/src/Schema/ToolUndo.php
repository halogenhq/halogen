<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolUndo extends WireObject
{
    public function __construct(
        public string $action,
        public string $expiresAt,
    ) {}
}
