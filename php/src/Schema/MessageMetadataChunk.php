<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class MessageMetadataChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'message-metadata'];

    public function __construct(public ConversationMessageMetadata $messageMetadata) {}
}
