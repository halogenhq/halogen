<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Group extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Group'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  list<Component>  $children
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     * @param  Map<int>|Absent  $columns
     */
    public function __construct(
        public array $children,
        public Visibility $visibility = new Visibility,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
        public Map|Absent $columns = Absent::Property,
        public bool|Absent $grow = Absent::Property,
        public bool|Absent $inlineLabel = Absent::Property,
        public LayoutRelationship|Absent $relationship = Absent::Property,
    ) {}
}
