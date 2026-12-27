<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DiscussionAnswer extends WireObject
{
    public function __construct(
        public DiscussionAnswerStatus $status,
        public DiscussionAnswerRead|Absent $read = Absent::Property,
    ) {}
}
