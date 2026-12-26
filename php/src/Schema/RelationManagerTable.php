<?php

declare(strict_types=1);

namespace Halogen\Schema;

use Illuminate\Contracts\Pagination\CursorPaginator;
use Illuminate\Contracts\Pagination\Paginator;

/** @internal */
final readonly class RelationManagerTable extends WireObject
{
    /**
     * @param  Map<list<string>>  $bulkActions
     * @param  Map<list<RecordAbility>>  $can
     * @param  Map<FilterForm>|Absent  $filterForms
     * @param  Map<list<FilterIndicator>>|Absent  $filterIndicators
     * @param  list<RecordGroup>|Absent  $groups
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>  $optionLabels
     * @param  Map<Map<RecordActionState>>  $recordActions
     * @param  Map<list<IconElement>>|Absent  $recordIconNodes
     * @param  Map<null|string>|Absent  $recordUrls
     * @param  Map<int|string>|Absent  $recordVersions
     * @param  CursorPaginator<int, ResourceRecord>|Paginator<int, ResourceRecord>  $records
     */
    public function __construct(
        public Map $bulkActions,
        public Map $can,
        public Map $optionLabels,
        public TableQuery $query,
        public Map $recordActions,
        public CursorPaginator|Paginator $records,
        public Resource $resource,
        public Map|Absent $filterForms = Absent::Property,
        public Map|Absent $filterIndicators = Absent::Property,
        public array|Absent $groups = Absent::Property,
        public Map|Absent $recordIconNodes = Absent::Property,
        public Map|Absent $recordUrls = Absent::Property,
        public Map|Absent $recordVersions = Absent::Property,
        public TableSummaries|Absent $summaries = Absent::Property,
    ) {}
}
