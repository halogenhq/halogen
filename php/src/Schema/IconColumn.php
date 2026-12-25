<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class IconColumn extends WireObject implements BuiltinColumn
{
    protected const array TAGS = ['component' => 'IconColumn'];

    protected const array SPREADS = ['columnBase'];

    /**
     * @param  list<ValueColor>|Absent  $colors
     * @param  list<ValueIcon>|Absent  $icons
     * @param  list<ValueLabel>|Absent  $labels
     * @param  list<Summarizer>|Absent  $summarizers
     */
    public function __construct(
        public ColumnBase $columnBase,
        public bool|Absent $boolean = Absent::Property,
        public array|Absent $colors = Absent::Property,
        public Color|CustomColor|Absent $falseColor = Absent::Property,
        public CustomIcon|Icon|Absent $falseIcon = Absent::Property,
        public bool|Absent $iconOnly = Absent::Property,
        public array|Absent $icons = Absent::Property,
        public array|Absent $labels = Absent::Property,
        public bool|Absent $openUrlInNewTab = Absent::Property,
        public IconSize|Absent $size = Absent::Property,
        public array|Absent $summarizers = Absent::Property,
        public Color|CustomColor|Absent $trueColor = Absent::Property,
        public CustomIcon|Icon|Absent $trueIcon = Absent::Property,
        public bool|Absent $wrap = Absent::Property,
    ) {}
}
