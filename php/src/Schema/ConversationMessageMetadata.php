<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ConversationMessageMetadata extends WireObject
{
    /** @param  list<SharedContextLabel>|Absent  $shared */
    public function __construct(
        public string $conversationId,
        public string $createdAt,
        public array|Absent $shared = Absent::Property,
        public MessageStatus|Absent $status = Absent::Property,
    ) {}
}
