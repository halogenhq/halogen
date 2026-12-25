<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenPartView extends WireObject
{
    public function __construct(
        public ScreenPartKind $type,
        public string|Absent $component = Absent::Property,
        public string|Absent $dataUrl = Absent::Property,
        public string|Absent $heading = Absent::Property,
        public string|Absent $listUrl = Absent::Property,
        public string|Absent $text = Absent::Property,
        public ScreenPartWidth|Absent $width = Absent::Property,
    ) {}
}
