<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class EntryBase extends WireObject
{
    /**
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     * @param  list<Operation>|Absent  $hiddenOn
     */
    public function __construct(
        public string $label,
        public string $name,
        public Alignment|Absent $alignment = Absent::Property,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
        public string|Absent $helperText = Absent::Property,
        public bool|Absent $hiddenLabel = Absent::Property,
        public array|Absent $hiddenOn = Absent::Property,
        public bool|Absent $inlineLabel = Absent::Property,
        public bool|Absent $openUrlInNewTab = Absent::Property,
        public string|Absent $placeholder = Absent::Property,
        public EntryAction|Absent $suffixAction = Absent::Property,
        public string|Absent $tooltip = Absent::Property,
    ) {}
}
