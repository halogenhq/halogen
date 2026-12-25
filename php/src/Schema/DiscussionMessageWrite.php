<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DiscussionMessageWrite extends WireObject
{
    /** @param  list<int|string>  $mentions */
    public function __construct(
        public string $body,
        public array $mentions,
        public string|Absent|null $parentId = Absent::Property,
    ) {}
}
