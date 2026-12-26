<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TextMessagePart extends WireObject implements ConversationPart
{
    protected const array TAGS = ['type' => 'text'];

    public function __construct(
        public string $text,
        public TextState|Absent $state = Absent::Property,
    ) {}
}
