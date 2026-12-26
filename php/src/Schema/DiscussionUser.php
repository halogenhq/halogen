<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DiscussionUser extends WireObject
{
    public function __construct(
        public int|string $id,
        public string $name,
        public string|Absent $avatarUrl = Absent::Property,
    ) {}
}
