<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class UndoneCall extends WireObject
{
    public function __construct(
        public string $conversationId,
        public string $toolCallId,
        public UndoneRun $undone,
    ) {}
}
