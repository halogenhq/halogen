<?php

declare(strict_types=1);

namespace Halogen\Table;

final readonly class Table
{
    /** @param list<Column> $columns */
    private function __construct(public array $columns) {}

    /** @param list<Column> $columns */
    public static function make(array $columns): self
    {
        return new self($columns);
    }
}
