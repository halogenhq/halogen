<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SubNavigationItem extends WireObject
{
    public function __construct(
        public string $label,
        public string $url,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public bool|Absent $isActive = Absent::Property,
    ) {}
}
