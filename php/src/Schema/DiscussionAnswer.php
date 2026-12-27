<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DiscussionAnswer extends WireObject
{
    /** @param  list<string>  $reads */
    public function __construct(
        public int $messages,
        public array $reads,
        public DiscussionAnswerStatus $status,
    ) {}
}
