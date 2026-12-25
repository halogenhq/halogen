<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class TableState extends WireObject
{
    public function __construct(
        public ?TableLayout $layout,
        public string $query,
    ) {}
}
