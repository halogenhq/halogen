<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToggleButtons extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'ToggleButtons'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  Map<Color|CustomColor>|Absent  $colors
     * @param  Map<int>|Absent  $columns
     * @param  list<string>|Absent  $disabledOptions
     * @param  Map<CustomIcon|Icon>|Absent  $icons
     * @param  list<SelectOption>|Absent  $options
     * @param  list<string>|string|Absent  $optionsFrom
     * @param  Map<string>|Absent  $tooltips
     */
    public function __construct(
        public FieldBase $fieldBase,
        public bool|Absent $boolean = Absent::Property,
        public Map|Absent $colors = Absent::Property,
        public Map|Absent $columns = Absent::Property,
        public array|Absent $disabledOptions = Absent::Property,
        public bool|Absent $fullWidth = Absent::Property,
        public GridDirection|Absent $gridDirection = Absent::Property,
        public bool|Absent $grouped = Absent::Property,
        public bool|Absent $hiddenButtonLabels = Absent::Property,
        public Map|Absent $icons = Absent::Property,
        public bool|Absent $multiple = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
        public array|Absent $options = Absent::Property,
        public array|string|Absent $optionsFrom = Absent::Property,
        public ActionSize|Absent $size = Absent::Property,
        public Map|Absent $tooltips = Absent::Property,
    ) {}
}
