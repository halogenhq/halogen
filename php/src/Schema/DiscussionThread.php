<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DiscussionThread extends WireObject
{
    /** @param  list<DiscussionMessage>  $messages */
    public function __construct(
        public array $messages,
        public int $unread,
        public DiscussionAssistant|Absent $assistant = Absent::Property,
        public string|Absent $before = Absent::Property,
        public bool|Absent $canPost = Absent::Property,
    ) {}
}
