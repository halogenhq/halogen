<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CodeEditor extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'CodeEditor'];

    protected const array SPREADS = ['fieldBase'];

    public function __construct(
        public FieldBase $fieldBase,
        public Language|Absent $language = Absent::Property,
        public bool|Absent $nullable = Absent::Property,
    ) {}
}
