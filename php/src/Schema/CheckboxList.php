<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CheckboxList extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'CheckboxList'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  Map<int>|Absent  $columns
     * @param  Map<string>|Absent  $descriptions
     * @param  list<string>|Absent  $disabledOptions
     * @param  list<OptionGroup>|Absent  $optionGroups
     * @param  list<SelectOption>|Absent  $options
     */
    public function __construct(
        public FieldBase $fieldBase,
        public bool|Absent $bulkToggleable = Absent::Property,
        public Map|Absent $columns = Absent::Property,
        public Map|Absent $descriptions = Absent::Property,
        public array|Absent $disabledOptions = Absent::Property,
        public GridDirection|Absent $gridDirection = Absent::Property,
        public int|Absent $maxItems = Absent::Property,
        public int|Absent $minItems = Absent::Property,
        public array|Absent $optionGroups = Absent::Property,
        public array|Absent $options = Absent::Property,
        public bool|Absent $recordOptions = Absent::Property,
        public Relationship|Absent $relationship = Absent::Property,
        public bool|Absent $searchable = Absent::Property,
    ) {}
}
