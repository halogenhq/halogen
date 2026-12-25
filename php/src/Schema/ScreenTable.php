<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenTable extends WireObject implements ScreenPart
{
    protected const array TAGS = ['type' => 'table'];

    /**
     * @param  list<string>|Absent  $columns
     * @param  Map<mixed>|Absent  $filters
     */
    public function __construct(
        public string $resource,
        public array|Absent $columns = Absent::Property,
        public Map|Absent $filters = Absent::Property,
        public string|Absent $group = Absent::Property,
        public string|Absent $heading = Absent::Property,
        public string|Absent $lens = Absent::Property,
        public int|string|Absent $parent = Absent::Property,
        public int|Absent $per_page = Absent::Property,
        public string|Absent $search = Absent::Property,
        public string|Absent $sort = Absent::Property,
        public string|Absent $tab = Absent::Property,
        public ScreenPartWidth|Absent $width = Absent::Property,
    ) {}
}
