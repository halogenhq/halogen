<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DiscussionAssistant extends WireObject
{
    /** @param  list<string>  $reads */
    public function __construct(
        public array $reads,
        public bool|Absent $isAnswering = Absent::Property,
    ) {}
}
