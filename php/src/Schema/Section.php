<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Section extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Section'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  list<Component>  $children
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     * @param  Map<int>|Absent  $columns
     * @param  list<FormAction|SectionAction>|Absent  $footerActions
     * @param  list<SectionHeaderAction>|Absent  $headerActions
     */
    public function __construct(
        public array $children,
        public string $heading,
        public Visibility $visibility = new Visibility,
        public bool|Absent $aside = Absent::Property,
        public bool|Absent $collapsed = Absent::Property,
        public bool|Absent $collapsible = Absent::Property,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
        public Map|Absent $columns = Absent::Property,
        public bool|Absent $compact = Absent::Property,
        public string|Absent $description = Absent::Property,
        public array|Absent $footerActions = Absent::Property,
        public bool|Absent $grow = Absent::Property,
        public array|Absent $headerActions = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public bool|Absent $inlineLabel = Absent::Property,
        public string|Absent $lazy = Absent::Property,
        public bool|Absent $persistCollapsed = Absent::Property,
        public bool|Absent $secondary = Absent::Property,
    ) {}
}
