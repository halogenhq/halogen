<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RecordPage extends WireObject
{
    /**
     * @param  list<ResourceRecord>  $data
     * @param  list<RecordGroup>|Absent  $groups
     * @param  list<Map<mixed>>|Absent  $links
     */
    public function __construct(
        public array $data,
        public ?string $next_page_url,
        public int $per_page,
        public ?string $prev_page_url,
        public int|Absent $current_page = Absent::Property,
        public string|Absent $current_page_url = Absent::Property,
        public string|Absent $first_page_url = Absent::Property,
        public int|Absent|null $from = Absent::Property,
        public array|Absent $groups = Absent::Property,
        public int|Absent $last_page = Absent::Property,
        public string|Absent $last_page_url = Absent::Property,
        public array|Absent $links = Absent::Property,
        public string|Absent|null $next_cursor = Absent::Property,
        public string|Absent $path = Absent::Property,
        public string|Absent|null $prev_cursor = Absent::Property,
        public TableSummaries|Absent $summaries = Absent::Property,
        public int|Absent|null $to = Absent::Property,
        public int|Absent $total = Absent::Property,
    ) {}
}
