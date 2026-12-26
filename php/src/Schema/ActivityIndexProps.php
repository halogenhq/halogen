<?php

declare(strict_types=1);

namespace Halogen\Schema;

use Illuminate\Contracts\Pagination\CursorPaginator;
use Illuminate\Contracts\Pagination\Paginator;

/** @internal */
final readonly class ActivityIndexProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    /**
     * @param  Map<list<RecordAbility>>  $can
     * @param  Map<null|string>  $recordUrls
     * @param  Map<list<IconElement>>|Absent  $recordIconNodes
     * @param  CursorPaginator<int, ResourceRecord>|Paginator<int, ResourceRecord>  $records
     */
    public function __construct(
        public SharedProps $sharedProps,
        public Map $can,
        public TableQuery $query,
        public Map $recordUrls,
        public CursorPaginator|Paginator $records,
        public Resource $resource,
        public Map|Absent $recordIconNodes = Absent::Property,
    ) {}
}
