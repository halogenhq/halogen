<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ConversationMessage extends WireObject
{
    /** @param  list<ConversationPart>  $parts */
    public function __construct(
        public string $id,
        public ConversationMessageMetadata $metadata,
        public array $parts,
        public MessageRole $role,
    ) {}
}
