<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActivityChange extends WireObject
{
    public function __construct(
        public string $field,
        public string $label,
        public mixed $new,
        public mixed $old,
        public Component|Absent $component = Absent::Property,
        public bool|Absent $masked = Absent::Property,
        public bool|Absent $restorable = Absent::Property,
    ) {}
}
