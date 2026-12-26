<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ConversationPage extends WireObject
{
    /** @param  list<Conversation>  $data */
    public function __construct(
        public array $data,
        public string|Absent $nextCursor = Absent::Property,
    ) {}
}
