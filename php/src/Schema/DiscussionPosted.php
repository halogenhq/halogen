<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DiscussionPosted extends WireObject
{
    /** @param  list<int|string>  $unnotified */
    public function __construct(
        public DiscussionMessage $message,
        public array $unnotified,
    ) {}
}
