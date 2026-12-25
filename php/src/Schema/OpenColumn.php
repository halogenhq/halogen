<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OpenColumn extends WireObject implements Column
{
    protected const array SPREADS = ['extra'];

    /** @param  Map<mixed>  $extra */
    public function __construct(
        public string $component,
        public string $label,
        public string $name,
        public bool $searchable,
        public bool $sortable,
        public bool $toggleable,
        public Map $extra = new Map,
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
