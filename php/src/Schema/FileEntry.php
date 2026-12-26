<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FileEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'FileEntry'];

    protected const array SPREADS = ['entryBase'];

    public function __construct(
        public EntryBase $entryBase,
    ) {}
}
