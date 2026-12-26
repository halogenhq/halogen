<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class BoardColumn extends WireObject
{
    public function __construct(
        public string $label,
        public string $value,
        public Color|CustomColor|Absent $color = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
    ) {}
}
