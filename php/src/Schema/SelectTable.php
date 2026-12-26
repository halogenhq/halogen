<?php

declare(strict_types=1);

namespace Halogen\Schema;

use Illuminate\Contracts\Pagination\CursorPaginator;
use Illuminate\Contracts\Pagination\Paginator;

/** @internal */
final readonly class SelectTable extends WireObject
{
    /**
     * @param  list<SelectOption>  $options
     * @param  Map<list<IconElement>>|Absent  $recordIconNodes
     * @param  CursorPaginator<int, ResourceRecord>|Paginator<int, ResourceRecord>  $records
     */
    public function __construct(
        public array $options,
        public TableQuery $query,
        public CursorPaginator|Paginator $records,
        public Resource $resource,
        public Map|Absent $recordIconNodes = Absent::Property,
    ) {}
}
