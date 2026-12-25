<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class StatsOverview extends WireObject
{
    /**
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  list<Stat>  $stats
     */
    public function __construct(
        public array $stats,
        public WidgetEmptyState|Absent $emptyState = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
    ) {}
}
