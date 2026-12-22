<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class Conflict extends WireObject
{
    /** @param  Map<mixed>  $theirs */
    public function __construct(
        public Map $theirs,
        public int|string $version,
    ) {}
}
