<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DiscussionAnswerRead extends WireObject
{
    /** @param  list<string>  $fields */
    public function __construct(
        public array $fields,
        public int $messages,
    ) {}
}
