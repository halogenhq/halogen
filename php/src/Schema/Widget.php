<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Widget extends WireObject
{
    /** @param  Map<'full'|int>|Absent  $columnSpan */
    public function __construct(
        public string $component,
        public string $name,
        public Map|Absent $columnSpan = Absent::Property,
        public string|Absent $description = Absent::Property,
        public bool|Absent $eager = Absent::Property,
        public string|Absent $heading = Absent::Property,
        public int|Absent $placeholderHeight = Absent::Property,
        public int|Absent $pollingInterval = Absent::Property,
        public ContainerSize|Absent $visibleFrom = Absent::Property,
        public bool|Absent $whenVisible = Absent::Property,
    ) {}
}
