<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TimePicker extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'TimePicker'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public string|Absent $maxTime = Absent::Property,
        public string|Absent $minTime = Absent::Property,
        public int|Absent $minutesStep = Absent::Property,
        public bool|Absent $native = Absent::Property,
        public bool|Absent $withoutSeconds = Absent::Property,
    ) {}
}
