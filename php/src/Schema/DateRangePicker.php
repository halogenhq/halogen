<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DateRangePicker extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'DateRangePicker'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  list<Component>  $children
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     */
    public function __construct(
        public array $children,
        public string $label,
        public Visibility $visibility = new Visibility,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
        public string|Absent $helperText = Absent::Property,
        public bool|Absent $hiddenLabel = Absent::Property,
    ) {}
}
