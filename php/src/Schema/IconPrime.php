<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class IconPrime extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Icon'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     */
    public function __construct(
        public CustomIcon|Icon $icon,
        public Visibility $visibility = new Visibility,
        public Color|CustomColor|Absent $color = Absent::Property,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
        public string|Absent $label = Absent::Property,
    ) {}
}
