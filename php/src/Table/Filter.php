<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\BuiltinFilter;
use Halogen\Schema\FilterBase;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

abstract class Filter
{
    /** The filter's name in the query string, `filter[name]`. */
    public private(set) string $name;

    public private(set) string $label;

    private bool $isAlwaysVisible = false;

    /** @internal */
    public private(set) bool $isPromoted = false;

    /** @param ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|null $column None for a filter of a query, which has a name. */
    final protected function __construct(public readonly ModelColumn|RelatedColumn|null $column, string $name = '')
    {
        $this->name = $column instanceof RelatedColumn ? $column->relation() : $column?->name() ?? $name;
        $this->label = $column === null ? Words::text((new Name($this->name))->label()) : Words::column($this->name);
    }

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    /** @internal */
    abstract public function toSchema(): BuiltinFilter;

    /**
     * What the filter takes of the values that a query string gives it, or null for nothing.
     *
     * @internal
     *
     * @param  string|list<string>  $asked
     * @return string|list<string>|null
     */
    abstract public function read(string|array $asked): string|array|null;

    /**
     * What the list keeps while its query string sets no filter.
     *
     * @internal
     *
     * @return string|list<string>|null
     */
    abstract public function initial(): string|array|null;

    /**
     * @internal
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  string|list<string>  $value  What `read()` returned.
     */
    abstract public function apply(Builder $query, string|array $value): void;

    /**
     * What the filter's setters contradict.
     *
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return [];
    }

    /** Tells two filters of one column apart. */
    public function name(string $name): static
    {
        $this->name = $name;

        return $this;
    }

    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
    }

    /** Shows the filter beside the search rather than in the filters' form. */
    public function alwaysVisible(): static
    {
        $this->isAlwaysVisible = true;

        return $this;
    }

    /** Shows the filter as a button of its own beside the search, which applies as it changes. A table promotes three at most. */
    public function promoted(): static
    {
        $this->isPromoted = true;

        return $this;
    }

    protected function base(): FilterBase
    {
        return new FilterBase($this->label, $this->name, alwaysOn: $this->isAlwaysVisible ?: Absent::Property, promoted: $this->isPromoted ?: Absent::Property);
    }
}
