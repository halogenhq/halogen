<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActivityPage extends WireObject
{
    /** @param  list<ActivityEntry>  $data */
    public function __construct(
        public array $data,
    ) {}
}
