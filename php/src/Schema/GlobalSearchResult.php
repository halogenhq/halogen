<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class GlobalSearchResult extends WireObject
{
    /**
     * @param  list<GlobalSearchResultAction>|Absent  $actions
     * @param  list<GlobalSearchResultDetail>|Absent  $details
     */
    public function __construct(
        public string $title,
        public string $url,
        public array|Absent $actions = Absent::Property,
        public array|Absent $details = Absent::Property,
    ) {}
}
