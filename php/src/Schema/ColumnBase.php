<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ColumnBase extends WireObject
{
    public function __construct(
        public string $label,
        public string $name,
        public bool $searchable,
        public bool $sortable,
        public bool $toggleable,
        public Alignment|Absent $alignment = Absent::Property,
        public CardRole|Absent $card = Absent::Property,
        public bool|Absent $grow = Absent::Property,
        public string|Absent $headerTooltip = Absent::Property,
        public bool|Absent $searchableIndividually = Absent::Property,
        public bool|Absent $toggledHiddenByDefault = Absent::Property,
        public VerticalAlignment|Absent $verticalAlignment = Absent::Property,
        public ContainerSize|Absent $visibleFrom = Absent::Property,
        public string|Absent $width = Absent::Property,
        public bool|Absent $wrapHeader = Absent::Property,
    ) {}
}
