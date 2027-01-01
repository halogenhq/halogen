<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SelectOption extends WireObject
{
    public function __construct(
        public string $label,
        public string $value,
        public string|Absent $description = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public string|Absent $image = Absent::Property,
        public string|Absent $parent = Absent::Property,
        /** @var Map<mixed>|Absent */
        public Map|Absent $props = Absent::Property,
    ) {}
}
