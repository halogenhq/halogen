<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class Builder extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Builder'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  Map<int>|Absent  $blockPickerColumns
     * @param  list<BuilderBlock>  $blocks
     */
    public function __construct(
        public FieldBase $fieldBase,
        public array $blocks,
        public Alignment|Absent $addActionAlignment = Absent::Property,
        public string|Absent $addActionLabel = Absent::Property,
        public bool|Absent $addBetween = Absent::Property,
        public bool|Absent $blockIcons = Absent::Property,
        public Map|Absent $blockPickerColumns = Absent::Property,
        public Width|Absent $blockPickerWidth = Absent::Property,
        public bool|Absent $blockPreviews = Absent::Property,
        public bool|Absent $cloneable = Absent::Property,
        public bool|Absent $collapsed = Absent::Property,
        public bool|Absent $collapsible = Absent::Property,
        public int|Absent $maxItems = Absent::Property,
        public int|Absent $minItems = Absent::Property,
        public bool|Absent $reorderableWithButtons = Absent::Property,
        public bool|Absent $requiresDeleteConfirmation = Absent::Property,
        public bool|Absent $searchable = Absent::Property,
        public bool|Absent $withoutAdding = Absent::Property,
        public bool|Absent $withoutBlockLabelTruncation = Absent::Property,
        public bool|Absent $withoutBlockNumbers = Absent::Property,
        public bool|Absent $withoutDeleting = Absent::Property,
        public bool|Absent $withoutReordering = Absent::Property,
    ) {}
}
