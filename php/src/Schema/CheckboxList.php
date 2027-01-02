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
     * @param  Map<CustomIcon|Icon>|Absent  $icons
     * @param  list<OptionGroup>|Absent  $optionGroups
     * @param  list<SelectOption>|Absent  $options
     * @param  list<string>|string|Absent  $optionsFrom
     */
    public function __construct(
        public FieldBase $fieldBase,
        public bool|Absent $bulkToggleable = Absent::Property,
        public bool|Absent $cards = Absent::Property,
        public Map|Absent $columns = Absent::Property,
        public Map|Absent $descriptions = Absent::Property,
        public array|Absent $disabledOptions = Absent::Property,
        public GridDirection|Absent $gridDirection = Absent::Property,
        public Map|Absent $icons = Absent::Property,
        public int|Absent $maxItems = Absent::Property,
        public int|Absent $minItems = Absent::Property,
        public array|Absent $optionGroups = Absent::Property,
        public array|Absent $options = Absent::Property,
        public array|string|Absent $optionsFrom = Absent::Property,
        public bool|Absent $recordOptions = Absent::Property,
        public Relationship|Absent $relationship = Absent::Property,
        public bool|Absent $searchable = Absent::Property,
    ) {}
}
