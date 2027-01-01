<?php

declare(strict_types=1);

namespace Halogen\Schema;

use Illuminate\Contracts\Pagination\CursorPaginator;
use Illuminate\Contracts\Pagination\Paginator;

/** @internal */
final readonly class TableWidgetData extends WireObject
{
    /**
     * @param  Map<list<RecordAbility>>  $can
     * @param  list<PlannerRow>|Absent  $plannerRows
     * @param  Map<Map<RecordActionState>>  $recordActions
     * @param  Map<list<IconElement>>|Absent  $recordIconNodes
     * @param  Map<null|string>|Absent  $recordUrls
     * @param  CursorPaginator<int, ResourceRecord>|Paginator<int, ResourceRecord>  $records
     */
    public function __construct(
        public Map $can,
        public bool $paginated,
        public TableQuery $query,
        public Map $recordActions,
        public CursorPaginator|Paginator $records,
        public Resource $resource,
        public string|Absent $listUrl = Absent::Property,
        public array|Absent $plannerRows = Absent::Property,
        public Map|Absent $recordIconNodes = Absent::Property,
        public Map|Absent $recordUrls = Absent::Property,
        public TableSummaries|Absent $summaries = Absent::Property,
    ) {}
}
