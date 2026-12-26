<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Textarea extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Textarea'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public bool|Absent $autosize = Absent::Property,
        public int|Absent $cols = Absent::Property,
        public int|Absent $maxLength = Absent::Property,
        public int|Absent $minLength = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
        public int|Absent $rows = Absent::Property,
        public bool|Absent $withoutGrammarly = Absent::Property,
    ) {}
}
