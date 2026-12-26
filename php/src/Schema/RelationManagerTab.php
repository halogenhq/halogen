<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RelationManagerTab extends WireObject
{
    /** @param  list<RelationManagerTab>|Absent  $managers */
    public function __construct(
        public string $label,
        public string $name,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public array|Absent $managers = Absent::Property,
    ) {}
}
