<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OneTimeCodeInput extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'OneTimeCodeInput'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public int $length,
        public bool|Absent $nullable = Absent::Property,
        public bool|Absent $submitOnCompletion = Absent::Property,
    ) {}
}
