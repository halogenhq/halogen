<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TreeSelect extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'TreeSelect'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public Relationship $relationship,
        public bool|Absent $expanded = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
    ) {}
}
