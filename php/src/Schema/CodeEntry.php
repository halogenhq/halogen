<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CodeEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'CodeEntry'];

    protected const array SPREADS = ['entryBase'];

    public function __construct(
        public EntryBase $entryBase,
        public bool|Absent $copyable = Absent::Property,
        public Language|Absent $language = Absent::Property,
    ) {}
}
