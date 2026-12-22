<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class TableState extends WireObject
{
    public function __construct(
        public string $query,
        public ?TableLayout $layout,
    ) {}
}
