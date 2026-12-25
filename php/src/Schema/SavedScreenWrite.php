<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SavedScreenWrite extends WireObject
{
    public function __construct(
        public string|Absent $copy = Absent::Property,
        public bool|Absent $pinned = Absent::Property,
        public bool|Absent $shared = Absent::Property,
        public ScreenSource|Absent $source = Absent::Property,
        public string|Absent $title = Absent::Property,
    ) {}
}
