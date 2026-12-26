<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class WidgetEmptyState extends WireObject
{
    public function __construct(
        public string $heading,
        public WidgetLink|Absent $action = Absent::Property,
        public string|Absent $description = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
    ) {}
}
