<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ProgressEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'ProgressEntry'];

    protected const array SPREADS = ['entryBase'];

    /** @param  list<ProgressThreshold>|Absent  $thresholds */
    public function __construct(
        public EntryBase $entryBase,
        public Color|CustomColor|Absent $color = Absent::Property,
        public float|int|Absent $maxValue = Absent::Property,
        public array|Absent $thresholds = Absent::Property,
    ) {}
}
