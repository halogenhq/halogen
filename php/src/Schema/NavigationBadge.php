<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class NavigationBadge extends WireObject
{
    public function __construct(
        public string $label,
        public Color|CustomColor|Absent $color = Absent::Property,
        public string|Absent $tooltip = Absent::Property,
    ) {}
}
