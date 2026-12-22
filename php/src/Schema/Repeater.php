<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class Repeater extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Repeater'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  list<Component>  $children
     * @param  Map<int>  $columns
     * @param  list<FormAction>|Absent  $extraItemActions
     * @param  Map<int>|Absent  $grid
     * @param  list<RepeaterColumn>|Absent  $table
     */
    public function __construct(
        public FieldBase $fieldBase,
        public array $children,
        public Map $columns,
        public Alignment|Absent $addActionAlignment = Absent::Property,
        public string|Absent $addActionLabel = Absent::Property,
        public bool|Absent $addBetween = Absent::Property,
        public bool|Absent $cloneable = Absent::Property,
        public bool|Absent $collapsed = Absent::Property,
        public bool|Absent $collapsible = Absent::Property,
        public bool|Absent $compact = Absent::Property,
        public int|Absent $defaultItems = Absent::Property,
        public array|Absent $extraItemActions = Absent::Property,
        public Map|Absent $grid = Absent::Property,
        public string|Absent $itemLabel = Absent::Property,
        public bool|Absent $itemNumbers = Absent::Property,
        public int|Absent $maxItems = Absent::Property,
        public int|Absent $minItems = Absent::Property,
        public bool|Absent $reorderableWithButtons = Absent::Property,
        public bool|Absent $requiresDeleteConfirmation = Absent::Property,
        public bool|Absent $simple = Absent::Property,
        public array|Absent $table = Absent::Property,
        public bool|Absent $withoutAdding = Absent::Property,
        public bool|Absent $withoutDeleting = Absent::Property,
        public bool|Absent $withoutItemLabelTruncation = Absent::Property,
        public bool|Absent $withoutReordering = Absent::Property,
    ) {}
}
