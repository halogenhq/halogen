<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class TableLayout extends WireObject
{
    /**
     * @param  Map<bool>  $columnVisibility
     * @param  list<string>  $columnOrder
     * @param  list<string>  $pinned
     * @param  Map<int>  $columnSizing
     */
    public function __construct(
        public Map $columnVisibility,
        public array $columnOrder,
        public array $pinned,
        public Map $columnSizing,
        public TableDensity $density,
    ) {}
}
