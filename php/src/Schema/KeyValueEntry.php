<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class KeyValueEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'KeyValueEntry'];

    protected const array SPREADS = ['entryBase'];

    public function __construct(
        public EntryBase $entryBase,
        public string|Absent $keyLabel = Absent::Property,
        public string|Absent $valueLabel = Absent::Property,
    ) {}
}
