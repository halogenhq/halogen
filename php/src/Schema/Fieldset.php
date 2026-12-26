<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Fieldset extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Fieldset'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  list<Component>  $children
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     * @param  Map<int>  $columns
     */
    public function __construct(
        public array $children,
        public Map $columns,
        public string $label,
        public Visibility $visibility = new Visibility,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
        public bool|Absent $contained = Absent::Property,
        public bool|Absent $inlineLabel = Absent::Property,
        public LayoutRelationship|Absent $relationship = Absent::Property,
    ) {}
}
