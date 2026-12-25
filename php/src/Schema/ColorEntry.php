<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ColorEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'ColorEntry'];

    protected const array SPREADS = ['entryBase'];

    public function __construct(
        public EntryBase $entryBase,
        public bool|Absent $copyable = Absent::Property,
        public bool|Absent $wrap = Absent::Property,
    ) {}
}
