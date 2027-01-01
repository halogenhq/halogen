<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TableQuery extends WireObject
{
    /**
     * @param  Map<FilterValue>  $filters
     * @param  Map<int>|Absent  $limits
     * @param  Map<string>  $searchColumns
     * @param  list<SortLevel>  $sort
     */
    public function __construct(
        public ?string $cursor,
        public Map $filters,
        public ?SortLevel $group,
        public ?int $page,
        public ?int $perPage,
        public ?string $search,
        public Map $searchColumns,
        public array $sort,
        public ?string $tab,
        public CalendarView|Absent $calendar = Absent::Property,
        public string|Absent $date = Absent::Property,
        public ListLayout|Absent $layout = Absent::Property,
        public Map|Absent $limits = Absent::Property,
        public string|Absent $locale = Absent::Property,
        public PlannerView|Absent $planner = Absent::Property,
    ) {}
}
