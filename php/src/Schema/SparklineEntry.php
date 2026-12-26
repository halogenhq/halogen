<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SparklineEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'SparklineEntry'];

    protected const array SPREADS = ['entryBase'];

    public function __construct(
        public EntryBase $entryBase,
        public Color|CustomColor|Absent $color = Absent::Property,
    ) {}
}
