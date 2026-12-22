<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class Select extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Select'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  list<string>|Absent  $disabledOptions
     * @param  list<OptionGroup>|Absent  $optionGroups
     * @param  list<SelectOption>|Absent  $options
     * @param  list<string>|string|Absent  $optionsFrom
     * @param  Map<OptionModals>|Absent  $typeModals
     */
    public function __construct(
        public FieldBase $fieldBase,
        public bool|Absent $boolean = Absent::Property,
        public bool|Absent $createOptionForm = Absent::Property,
        public array|Absent $disabledOptions = Absent::Property,
        public bool|Absent $distinctSiblingOptions = Absent::Property,
        public bool|Absent $editOptionForm = Absent::Property,
        public string|Absent $loadingMessage = Absent::Property,
        public int|Absent $maxItems = Absent::Property,
        public int|Absent $minItems = Absent::Property,
        public bool|Absent $multiple = Absent::Property,
        public string|Absent $noOptionsMessage = Absent::Property,
        public string|Absent $noSearchResultsMessage = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
        public array|Absent $optionGroups = Absent::Property,
        public array|Absent $options = Absent::Property,
        public array|string|Absent $optionsFrom = Absent::Property,
        public OptionsSource|Absent $optionsSource = Absent::Property,
        public SelectPosition|Absent $position = Absent::Property,
        public string|Absent $prefix = Absent::Property,
        public CustomIcon|Icon|Absent $prefixIcon = Absent::Property,
        public Relationship|Absent $relationship = Absent::Property,
        public bool|Absent $reorderable = Absent::Property,
        public int|Absent $searchDebounce = Absent::Property,
        public string|Absent $searchPrompt = Absent::Property,
        public bool|Absent $searchResults = Absent::Property,
        public bool|Absent $searchable = Absent::Property,
        public string|Absent $searchingMessage = Absent::Property,
        public string|Absent $suffix = Absent::Property,
        public CustomIcon|Icon|Absent $suffixIcon = Absent::Property,
        public bool|Absent $tableSelect = Absent::Property,
        public Map|Absent $typeModals = Absent::Property,
        public bool|Absent $withoutOptionLabelWrapping = Absent::Property,
        public bool|Absent $withoutSelectablePlaceholder = Absent::Property,
    ) {}
}
