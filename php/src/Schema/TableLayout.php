<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TableLayout extends WireObject
{
    /**
     * @param  list<string>  $columnOrder
     * @param  Map<int>  $columnSizing
     * @param  Map<bool>  $columnVisibility
     * @param  list<string>  $pinned
     */
    public function __construct(
        public array $columnOrder,
        public Map $columnSizing,
        public Map $columnVisibility,
        public TableDensity $density,
        public array $pinned,
    ) {}
}
