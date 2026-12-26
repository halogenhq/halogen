<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ConversationMessageWrite extends WireObject
{
    /** @param  list<SharedContext>|Absent  $context */
    public function __construct(
        public string $text,
        public array|Absent $context = Absent::Property,
    ) {}
}
