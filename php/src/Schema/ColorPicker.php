<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ColorPicker extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'ColorPicker'];

    protected const array SPREADS = ['fieldBase'];

    /** @param  list<string>|Absent  $swatches */
    public function __construct(
        public FieldBase $fieldBase,
        public bool|Absent $alpha = Absent::Property,
        public ColorFormat|Absent $format = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
        public array|Absent $swatches = Absent::Property,
    ) {}
}
