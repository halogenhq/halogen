<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Discussion extends WireObject
{
    public function __construct(
        public string $url,
        public bool|Absent $canPost = Absent::Property,
        public string|Absent $latest = Absent::Property,
        public int|Absent $pollingInterval = Absent::Property,
    ) {}
}
