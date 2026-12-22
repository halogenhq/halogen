<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ScreenSource extends WireObject
{
    public function __construct(
        public string $conversationId,
        public string $toolCallId,
    ) {}
}
