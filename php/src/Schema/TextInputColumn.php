<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TextInputColumn extends WireObject implements BuiltinColumn
{
    protected const array TAGS = ['component' => 'TextInputColumn'];

    protected const array SPREADS = ['columnBase'];

    /** @param  list<Summarizer>|Absent  $summarizers */
    public function __construct(
        public ColumnBase $columnBase,
        public InputMode|Absent $inputMode = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
        public string|Absent $placeholder = Absent::Property,
        public string|Absent $prefix = Absent::Property,
        public CustomIcon|Icon|Absent $prefixIcon = Absent::Property,
        public Color|CustomColor|Absent $prefixIconColor = Absent::Property,
        public float|int|Absent $step = Absent::Property,
        public string|Absent $suffix = Absent::Property,
        public CustomIcon|Icon|Absent $suffixIcon = Absent::Property,
        public Color|CustomColor|Absent $suffixIconColor = Absent::Property,
        public array|Absent $summarizers = Absent::Property,
        public TextInputType|Absent $type = Absent::Property,
        public bool|Absent $withoutOptimistic = Absent::Property,
    ) {}
}
