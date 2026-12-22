<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class Board extends WireObject
{
    /** @param  list<BoardColumn>|Absent  $columns */
    public function __construct(
        public string $column,
        public array|Absent $columns = Absent::Property,
    ) {}
}
