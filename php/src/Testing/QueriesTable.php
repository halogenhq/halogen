<?php

declare(strict_types=1);

namespace Halogen\Testing;

use BackedEnum;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use SortDirection;

/** The search, the sorts, the filters and the tab with which a list opens, or on which a bulk action runs. */
trait QueriesTable
{
    /** @var array<string, mixed> */
    private array $query = [];

    /** Any other parameter of the list, such as `page` and `per_page`. */
    public function query(string $name, mixed $value): static
    {
        $tester = clone $this;
        $tester->query[$name] = $value;

        return $tester;
    }

    public function search(string $search): static
    {
        return $this->query('search', $search);
    }

    /** @param Column<*, mixed>|RelatedColumn<*, mixed>|string $column */
    public function sort(Column|RelatedColumn|string $column, SortDirection $direction = SortDirection::Ascending): static
    {
        $sort = ($direction === SortDirection::Descending ? '-' : '').WireNames::column($column);

        return $this->query('sort', isset($this->query['sort']) && is_string($this->query['sort']) ? "{$this->query['sort']},{$sort}" : $sort);
    }

    /**
     * @param  Column<*, mixed>|RelatedColumn<*, mixed>|string  $filter
     * @param  bool|int|string|BackedEnum|list<int|string|BackedEnum>  $value
     */
    public function filter(Column|RelatedColumn|string $filter, bool|int|string|BackedEnum|array $value): static
    {
        $filters = is_array($this->query['filter'] ?? null) ? $this->query['filter'] : [];
        $text = fn (bool|int|string|BackedEnum $one): string => match (true) {
            $one instanceof BackedEnum => (string) $one->value,
            is_bool($one) => $one ? '1' : '0',
            default => (string) $one,
        };

        return $this->query('filter', [...$filters, WireNames::column($filter) => is_array($value) ? array_map($text, $value) : $text($value)]);
    }

    public function tab(string $tab): static
    {
        return $this->query('tab', $tab);
    }
}
