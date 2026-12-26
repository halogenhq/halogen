<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FiltersFormGrid extends WireObject implements FiltersFormComponent
{
    protected const array TAGS = ['kind' => 'grid'];

    /**
     * @param  Map<int>  $columns
     * @param  list<string>  $filters
     */
    public function __construct(
        public Map $columns,
        public array $filters,
    ) {}
}
