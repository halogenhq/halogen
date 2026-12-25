<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ConversationMessages extends WireObject
{
    /** @param  list<ConversationMessage>  $messages */
    public function __construct(
        public Conversation $conversation,
        public array $messages,
    ) {}
}
