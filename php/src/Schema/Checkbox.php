<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Checkbox extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Checkbox'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public bool|Absent $accepted = Absent::Property,
    ) {}
}
