<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DashboardLayoutWidget extends WireObject
{
    /** @param 'full'|int|Absent $columnSpan */
    public function __construct(
        public string $name,
        public string|int|Absent $columnSpan = Absent::Property,
    ) {}
}
