<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class GlobalSearchResultGroup extends WireObject
{
    /** @param  list<GlobalSearchResult>  $results */
    public function __construct(
        public string $label,
        public array $results,
        public string|Absent $allResultsUrl = Absent::Property,
        public string|Absent $provider = Absent::Property,
        public string|Absent $resource = Absent::Property,
    ) {}
}
