<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class MenuItem extends WireObject
{
    public function __construct(
        public string $label,
        public Action|Absent $action = Absent::Property,
        public Color|CustomColor|Absent $color = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public bool|Absent $openUrlInNewTab = Absent::Property,
        public string|Absent $url = Absent::Property,
    ) {}
}
