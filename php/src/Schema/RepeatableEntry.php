<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RepeatableEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'RepeatableEntry'];

    protected const array SPREADS = ['entryBase'];

    /**
     * @param  list<Component>  $children
     * @param  Map<int>  $columns
     * @param  Map<int>|Absent  $grid
     * @param  list<RepeatableEntryColumn>|Absent  $table
     */
    public function __construct(
        public EntryBase $entryBase,
        public array $children,
        public Map $columns,
        public bool|Absent $contained = Absent::Property,
        public Map|Absent $grid = Absent::Property,
        public array|Absent $table = Absent::Property,
    ) {}
}
