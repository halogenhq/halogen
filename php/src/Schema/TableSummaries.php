<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TableSummaries extends WireObject
{
    /**
     * @param  Map<ColumnSummary>|null  $all
     * @param  Map<ColumnSummary>|Absent  $page
     */
    public function __construct(
        public ?Map $all,
        public Map|Absent $page = Absent::Property,
    ) {}
}
