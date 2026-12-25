<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class IconPicker extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'IconPicker'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public bool|Absent $nullable = Absent::Property,
    ) {}
}
