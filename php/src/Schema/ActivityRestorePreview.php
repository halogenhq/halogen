<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActivityRestorePreview extends WireObject
{
    /** @param  list<ActivityChange>  $changes */
    public function __construct(
        public array $changes,
        public int|string|Absent $version = Absent::Property,
    ) {}
}
