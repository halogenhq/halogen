<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TextFormat extends WireObject
{
    /**
     * @param  list<ValueColor>|Absent  $colors
     * @param  list<ValueLabel>|Absent  $labels
     */
    public function __construct(
        public bool|Absent $avatar = Absent::Property,
        public bool|Absent $badge = Absent::Property,
        public bool|Absent $bulleted = Absent::Property,
        public Color|CustomColor|Absent $color = Absent::Property,
        public array|Absent $colors = Absent::Property,
        public bool|Absent $copyable = Absent::Property,
        public DateStyle|Absent $dateStyle = Absent::Property,
        public DateFormat|Absent $dateTooltip = Absent::Property,
        public bool|Absent $expandableLimitedList = Absent::Property,
        public FontFamily|Absent $fontFamily = Absent::Property,
        public DateFormat|Absent $format = Absent::Property,
        public bool|Absent $html = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public array|Absent $labels = Absent::Property,
        public int|Absent $limit = Absent::Property,
        public int|Absent $limitList = Absent::Property,
        public int|Absent $lineClamp = Absent::Property,
        public bool|Absent $list = Absent::Property,
        public CodeKind|Absent $nameOf = Absent::Property,
        public NumberFormat|Absent $numeric = Absent::Property,
        public PhoneFormat|Absent $phone = Absent::Property,
        public string|Absent $prefix = Absent::Property,
        public string|Absent $separator = Absent::Property,
        public TextSize|Absent $size = Absent::Property,
        public string|Absent $suffix = Absent::Property,
        public DateStyle|Absent $timeStyle = Absent::Property,
        public string|Absent $timezone = Absent::Property,
        public FontWeight|Absent $weight = Absent::Property,
        public int|Absent $words = Absent::Property,
        public bool|Absent $wrap = Absent::Property,
    ) {}
}
