<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class SavedViewWrite extends WireObject
{
    public function __construct(
        public string|Absent $name = Absent::Property,
        public string|Absent|null $query = Absent::Property,
        public TableLayout|Absent|null $layout = Absent::Property,
        public bool|Absent $isDefault = Absent::Property,
        public bool|Absent $shared = Absent::Property,
    ) {}
}
