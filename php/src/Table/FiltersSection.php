<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Schema\Absent;
use Halogen\Schema\FiltersFormSection;
use Halogen\Schema\Map;
use Halogen\Support\Responsive;

/** Some of a table's filters under a heading. */
final class FiltersSection implements FiltersFormPart
{
    /** @var Map<int>|null */
    private ?Map $columns = null;

    private ?string $description = null;

    private bool $isCollapsible = false;

    /** @param list<string> $filters */
    private function __construct(private readonly string $heading, private readonly array $filters) {}

    /** @param list<string> $filters The names of the filters, in order. */
    public static function make(string $heading, array $filters): self
    {
        return new self($heading, $filters);
    }

    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    /** @param int|array<string, int> $columns By the size of the section, as in `['default' => 1, 'md' => 2]`. */
    public function columns(int|array $columns): self
    {
        $this->columns = is_int($columns) ? Responsive::columns($columns) : Responsive::counts($columns);

        return $this;
    }

    public function collapsible(): self
    {
        $this->isCollapsible = true;

        return $this;
    }

    /** @internal */
    public function names(): array
    {
        return $this->filters;
    }

    /** @internal */
    public function toSchema(array $shown): ?FiltersFormSection
    {
        $filters = array_values(array_intersect($this->filters, $shown));

        return $filters === [] ? null : new FiltersFormSection(
            $filters,
            $this->heading,
            collapsible: $this->isCollapsible ?: Absent::Property,
            columns: $this->columns ?? Absent::Property,
            description: $this->description ?? Absent::Property,
        );
    }
}
