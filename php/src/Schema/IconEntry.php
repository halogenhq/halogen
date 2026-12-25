<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class IconEntry extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'IconEntry'];

    protected const array SPREADS = ['entryBase'];

    /**
     * @param  list<ValueColor>|Absent  $colors
     * @param  list<ValueIcon>|Absent  $icons
     * @param  list<ValueLabel>|Absent  $labels
     */
    public function __construct(
        public EntryBase $entryBase,
        public bool|Absent $boolean = Absent::Property,
        public array|Absent $colors = Absent::Property,
        public Color|CustomColor|Absent $falseColor = Absent::Property,
        public CustomIcon|Icon|Absent $falseIcon = Absent::Property,
        public bool|Absent $iconOnly = Absent::Property,
        public array|Absent $icons = Absent::Property,
        public array|Absent $labels = Absent::Property,
        public IconSize|Absent $size = Absent::Property,
        public Color|CustomColor|Absent $trueColor = Absent::Property,
        public CustomIcon|Icon|Absent $trueIcon = Absent::Property,
        public bool|Absent $wrap = Absent::Property,
    ) {}
}
