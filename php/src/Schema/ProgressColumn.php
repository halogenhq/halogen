<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ProgressColumn extends WireObject implements BuiltinColumn
{
    protected const array TAGS = ['component' => 'ProgressColumn'];

    protected const array SPREADS = ['columnBase'];

    /**
     * @param  list<Summarizer>|Absent  $summarizers
     * @param  list<ProgressThreshold>|Absent  $thresholds
     */
    public function __construct(
        public ColumnBase $columnBase,
        public Color|CustomColor|Absent $color = Absent::Property,
        public float|int|Absent $maxValue = Absent::Property,
        public string|Absent $placeholder = Absent::Property,
        public array|Absent $summarizers = Absent::Property,
        public array|Absent $thresholds = Absent::Property,
    ) {}
}
