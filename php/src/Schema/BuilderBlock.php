<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class BuilderBlock extends WireObject
{
    /**
     * @param  list<Component>  $children
     * @param  Map<int>  $columns
     */
    public function __construct(
        public array $children,
        public Map $columns,
        public string $label,
        public string $name,
        public string|Absent $group = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public int|Absent $maxItems = Absent::Property,
    ) {}
}
