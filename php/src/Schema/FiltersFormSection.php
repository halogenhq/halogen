<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FiltersFormSection extends WireObject implements FiltersFormComponent
{
    protected const array TAGS = ['kind' => 'section'];

    /**
     * @param  Map<int>|Absent  $columns
     * @param  list<string>  $filters
     */
    public function __construct(
        public array $filters,
        public string $heading,
        public bool|Absent $collapsible = Absent::Property,
        public Map|Absent $columns = Absent::Property,
        public string|Absent $description = Absent::Property,
    ) {}
}
