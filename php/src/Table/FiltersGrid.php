<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Schema\FiltersFormGrid;
use Halogen\Support\Responsive;

/** Some of a table's filters in columns of their own. */
final class FiltersGrid implements FiltersFormPart
{
    /** @var int|array<string, int> */
    private int|array $columns = 1;

    /** @param list<string> $filters */
    private function __construct(private readonly array $filters) {}

    /** @param list<string> $filters The names of the filters, in order. */
    public static function make(array $filters): self
    {
        return new self($filters);
    }

    /** @param int|array<string, int> $columns By the size of the grid's container, as in `['default' => 1, 'md' => 2]`. */
    public function columns(int|array $columns): self
    {
        $this->columns = $columns;

        return $this;
    }

    /** @internal */
    public function names(): array
    {
        return $this->filters;
    }

    /** @internal */
    public function toSchema(array $shown): ?FiltersFormGrid
    {
        $filters = array_values(array_intersect($this->filters, $shown));

        return $filters === [] ? null : new FiltersFormGrid(is_int($this->columns) ? Responsive::columns($this->columns) : Responsive::counts($this->columns), $filters);
    }
}
