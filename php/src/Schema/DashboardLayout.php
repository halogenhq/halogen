<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DashboardLayout extends WireObject
{
    /** @param list<Widget> $hidden */
    public function __construct(
        public array $hidden,
        public string $url,
        public bool|Absent $isCustomized = Absent::Property,
    ) {}
}
