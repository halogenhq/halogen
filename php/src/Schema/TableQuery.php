<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class TableQuery extends WireObject
{
    /**
     * @param  Map<string>  $searchColumns
     * @param  list<SortLevel>  $sort
     * @param  Map<FilterValue>  $filters
     * @param  Map<int>|Absent  $limits
     */
    public function __construct(
        public ?string $search,
        public Map $searchColumns,
        public array $sort,
        public ?SortLevel $group,
        public ?int $page,
        public ?string $cursor,
        public ?int $perPage,
        public Map $filters,
        public ?string $tab,
        public string|Absent $locale = Absent::Property,
        public ListLayout|Absent $layout = Absent::Property,
        public Map|Absent $limits = Absent::Property,
        public CalendarView|Absent $calendar = Absent::Property,
        public string|Absent $date = Absent::Property,
    ) {}
}
