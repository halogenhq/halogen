<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FieldSlotText extends WireObject implements FieldSlot
{
    protected const array TAGS = ['type' => 'text'];

    public function __construct(
        public Color|CustomColor|Absent $color = Absent::Property,
        public string|Absent $html = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public string|Absent $text = Absent::Property,
    ) {}
}
