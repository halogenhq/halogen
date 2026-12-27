<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Dashboard extends WireObject
{
    protected const array TAGS = ['v' => 1];

    /**
     * @param  Map<int>  $columns
     * @param  list<ActionItem>|Absent  $headerActions
     * @param  list<Widget>  $widgets
     */
    public function __construct(
        public Map $columns,
        public string $title,
        public string $url,
        public array $widgets,
        public Form|Absent $filters = Absent::Property,
        public bool|Absent $filtersInModal = Absent::Property,
        public array|Absent $headerActions = Absent::Property,
        public DashboardLayout|Absent $layout = Absent::Property,
        public bool|Absent $persistFilters = Absent::Property,
    ) {}
}
