<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class CellState extends WireObject
{
    public function __construct(
        public Color|CustomColor|Absent $color = Absent::Property,
        public string|Absent $description = Absent::Property,
        public bool|Absent $disabled = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public string|Absent $label = Absent::Property,
        public string|Absent $peek = Absent::Property,
        public string|Absent $tooltip = Absent::Property,
        public string|Absent $url = Absent::Property,
    ) {}
}
