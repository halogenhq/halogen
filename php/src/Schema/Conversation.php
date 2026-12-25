<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Conversation extends WireObject
{
    public function __construct(
        public string $id,
        public string $lastMessageAt,
        public string $title,
        public MessageStatus|Absent $status = Absent::Property,
    ) {}
}
