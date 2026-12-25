<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SelectColumn extends WireObject implements BuiltinColumn
{
    protected const array TAGS = ['component' => 'SelectColumn'];

    protected const array SPREADS = ['columnBase'];

    /**
     * @param  list<string>|Absent  $disabledOptions
     * @param  list<SelectOption>|Absent  $options
     */
    public function __construct(
        public ColumnBase $columnBase,
        public array|Absent $disabledOptions = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
        public array|Absent $options = Absent::Property,
        public string|Absent $placeholder = Absent::Property,
        public Relationship|Absent $relationship = Absent::Property,
        public bool|Absent $searchableOptions = Absent::Property,
        public bool|Absent $withoutOptimistic = Absent::Property,
        public bool|Absent $withoutSelectablePlaceholder = Absent::Property,
    ) {}
}
