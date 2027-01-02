<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\Filter as Schema;
use Halogen\Schema\FilterBase;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;

abstract class Filter
{
    /** The filter's name in the query string, `filter[name]`. */
    public private(set) string $name;

    public string $label {
        get => $this->given ?? ($this->column === null ? Words::text((new Name($this->declared))->label()) : Words::column($this->declared));
    }

    private ?string $given = null;

    // Another name in the URL leaves the label as it is.
    private readonly string $declared;

    private bool $isAlwaysVisible = false;

    /** @internal */
    public private(set) bool $isPromoted = false;

    /** @internal */
    public private(set) ?string $ability = null;

    /** @param ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|null $column None for a filter of a query, which has a name. */
    final protected function __construct(public readonly ModelColumn|RelatedColumn|null $column, string $name = '')
    {
        $this->name = $column instanceof RelatedColumn ? $column->relation() : $column?->name() ?? $name;
        $this->declared = $this->name;
    }

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    /** @internal */
    abstract public function toSchema(): Schema;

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
        $this->given = $label;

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

    /**
     * Shows the filter to a user whom the policy's method allows. Anyone else's address that names it reads no more than one
     * that names no filter. The records themselves are the policy's and the query's to guard.
     */
    public function visibleFor(string $ability): static
    {
        $this->ability = $ability;

        return $this;
    }

    protected function base(): FilterBase
    {
        return new FilterBase($this->label, $this->name, alwaysOn: $this->isAlwaysVisible ?: Absent::Property, promoted: $this->isPromoted ?: Absent::Property);
    }
}
