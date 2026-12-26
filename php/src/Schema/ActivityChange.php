<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActivityChange extends WireObject
{
    /**
     * @param  Map<string>|Absent  $itemKeys
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>|Absent  $optionLabels
     */
    public function __construct(
        public string $field,
        public string $label,
        public mixed $new,
        public mixed $old,
        public Component|Absent $component = Absent::Property,
        public Map|Absent $itemKeys = Absent::Property,
        public bool|Absent $masked = Absent::Property,
        public Map|Absent $optionLabels = Absent::Property,
        public bool|Absent $restorable = Absent::Property,
    ) {}
}
