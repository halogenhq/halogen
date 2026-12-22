<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class Hidden extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Hidden'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(public FieldBase $fieldBase) {}
}
