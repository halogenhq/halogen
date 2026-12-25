<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TableTab extends WireObject
{
    public function __construct(
        public string $label,
        public string $name,
        public Color|CustomColor|Absent $badgeColor = Absent::Property,
        public bool|Absent $badgeCount = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
    ) {}
}
