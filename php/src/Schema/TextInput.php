<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TextInput extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'TextInput'];

    protected const array SPREADS = ['fieldBase'];

    /**
     * @param  list<string>|Absent  $datalist
     * @param  list<MergeTag>|Absent  $mergeTags
     */
    public function __construct(
        public FieldBase $fieldBase,
        public Autocapitalize|Absent $autocapitalize = Absent::Property,
        public Autocomplete|Absent $autocomplete = Absent::Property,
        public bool|Absent $copyable = Absent::Property,
        public string|Absent $currency = Absent::Property,
        public string|Absent $currencyFrom = Absent::Property,
        public array|Absent $datalist = Absent::Property,
        public InputMode|Absent $inputMode = Absent::Property,
        public Mask|Absent $mask = Absent::Property,
        public int|Absent $maxLength = Absent::Property,
        public float|int|Absent $maxValue = Absent::Property,
        public array|Absent $mergeTags = Absent::Property,
        public int|Absent $minLength = Absent::Property,
        public float|int|Absent $minValue = Absent::Property,
        public bool|Absent $minorUnits = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
        public string|Absent $pattern = Absent::Property,
        public string|Absent $prefix = Absent::Property,
        public CustomIcon|Icon|Absent $prefixIcon = Absent::Property,
        public bool|Absent $revealable = Absent::Property,
        public float|int|Absent $step = Absent::Property,
        public string|Absent $suffix = Absent::Property,
        public CustomIcon|Icon|Absent $suffixIcon = Absent::Property,
        public TextInputType|Absent $type = Absent::Property,
    ) {}
}
