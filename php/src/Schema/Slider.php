<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Slider extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Slider'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public float|int $maxValue,
        public float|int $minValue,
        public bool|Absent $nullable = Absent::Property,
        public bool|Absent $range = Absent::Property,
        public float|int|Absent $step = Absent::Property,
    ) {}
}
