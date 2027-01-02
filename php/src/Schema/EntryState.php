<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class EntryState extends WireObject
{
    public function __construct(
        public Color|CustomColor|Absent $color = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public string|Absent $tooltip = Absent::Property,
    ) {}
}
