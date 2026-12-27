<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Builder extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Builder'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  list<BuilderBlock>  $blocks
     */
    public function __construct(
        public FieldBase $fieldBase,
        public array $blocks,
        public string|Absent $addActionLabel = Absent::Property,
        public bool|Absent $addBetween = Absent::Property,
        public bool|Absent $blockIcons = Absent::Property,
        public bool|Absent $blockPreviews = Absent::Property,
        public bool|Absent $cloneable = Absent::Property,
        public bool|Absent $collapsed = Absent::Property,
        public bool|Absent $collapsible = Absent::Property,
        public int|Absent $maxItems = Absent::Property,
        public int|Absent $minItems = Absent::Property,
        public bool|Absent $requiresDeleteConfirmation = Absent::Property,
        public bool|Absent $searchable = Absent::Property,
        public bool|Absent $withoutAdding = Absent::Property,
        public bool|Absent $withoutDeleting = Absent::Property,
        public bool|Absent $withoutReordering = Absent::Property,
        public bool|Absent $withoutReorderingButtons = Absent::Property,
    ) {}
}
