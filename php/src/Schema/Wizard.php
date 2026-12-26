<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Wizard extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Wizard'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  list<Component>  $children
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     * @param  list<Operation>|Absent  $skippableOn
     */
    public function __construct(
        public array $children,
        public Visibility $visibility = new Visibility,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
        public CustomIcon|Icon|Absent $completedIcon = Absent::Property,
        public array|Absent $skippableOn = Absent::Property,
        public string|Absent $startStep = Absent::Property,
        public string|Absent $submitLabel = Absent::Property,
    ) {}
}
