<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActivityRestorePreview extends WireObject
{
    /**
     * @param  list<ActivityChange>  $changes
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     */
    public function __construct(
        public array $changes,
        public Map|Absent $iconNodes = Absent::Property,
        public int|string|Absent $version = Absent::Property,
    ) {}
}
