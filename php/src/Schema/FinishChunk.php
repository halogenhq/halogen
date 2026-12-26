<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FinishChunk extends WireObject implements MessageChunk
{
    protected const array TAGS = ['type' => 'finish'];

    public function __construct(public ConversationMessageMetadata $messageMetadata) {}
}
