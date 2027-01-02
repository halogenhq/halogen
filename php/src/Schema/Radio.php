<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Radio extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Radio'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  Map<int>|Absent  $columns
     * @param  Map<string>|Absent  $descriptions
     * @param  list<string>|Absent  $disabledOptions
     * @param  Map<CustomIcon|Icon>|Absent  $icons
     * @param  list<SelectOption>|Absent  $options
     * @param  list<string>|string|Absent  $optionsFrom
     */
    public function __construct(
        public FieldBase $fieldBase,
        public bool|Absent $boolean = Absent::Property,
        public bool|Absent $cards = Absent::Property,
        public Map|Absent $columns = Absent::Property,
        public Map|Absent $descriptions = Absent::Property,
        public array|Absent $disabledOptions = Absent::Property,
        public GridDirection|Absent $gridDirection = Absent::Property,
        public Map|Absent $icons = Absent::Property,
        public bool|Absent $inline = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
        public array|Absent $options = Absent::Property,
        public array|string|Absent $optionsFrom = Absent::Property,
    ) {}
}
