<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class StartChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'start'];

    public function __construct(
        public string $messageId,
        public ConversationMessageMetadata $messageMetadata,
    ) {}
}
