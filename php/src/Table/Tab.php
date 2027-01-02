<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\TableTab;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** A tab above a list, which keeps some of its records and which `?tab=` opens. */
final class Tab
{
    /**
     * @internal
     *
     * @var list<array{ModelColumn<Model, mixed>, mixed}>
     */
    public private(set) array $filters = [];

    /** @internal */
    public private(set) bool $countsRecords = false;

    /** @internal */
    public private(set) ?string $ability = null;

    private ?string $label = null;

    private Icon|CustomIcon|null $icon = null;

    private Color|CustomColor|null $badgeColor = null;

    private ?Closure $query = null;

    private function __construct(public readonly string $name) {}

    public static function make(string $name): self
    {
        return new self($name);
    }

    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /** Shows how many records the tab keeps, which the list counts after the page loads. */
    public function badgeCount(): self
    {
        $this->countsRecords = true;

        return $this;
    }

    public function badgeColor(Color|CustomColor $color): self
    {
        $this->badgeColor = $color;

        return $this;
    }

    /**
     * Keeps the records whose column holds the value, one of a list of values, or nothing for null.
     *
     * @param  ModelColumn<Model, mixed>  $column
     */
    public function filter(ModelColumn $column, mixed $value): self
    {
        $this->filters[] = [$column, $value];

        return $this;
    }

    /**
     * Keeps the records that match the conditions which the closure adds.
     *
     * @template TModel of Model
     *
     * @param  Closure(Builder<TModel>): mixed  $query
     */
    public function queryUsing(Closure $query): self
    {
        $this->query = $query;

        return $this;
    }

    /**
     * Shows the tab to a user whom the policy's method allows. Anyone else's `?tab=` of it opens the first of theirs. The
     * records themselves are the policy's and the query's to guard.
     */
    public function visibleFor(string $ability): self
    {
        $this->ability = $ability;

        return $this;
    }

    /** @internal */
    public function keepsAll(): bool
    {
        return $this->filters === [] && $this->query === null;
    }

    /** @internal */
    public function toSchema(): TableTab
    {
        return new TableTab(
            $this->label ?? Words::text((new Name($this->name))->label()),
            $this->name,
            badgeColor: $this->badgeColor ?? Absent::Property,
            badgeCount: $this->countsRecords ?: Absent::Property,
            icon: $this->icon ?? Absent::Property,
        );
    }

    /**
     * @internal
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public function apply(Builder $query): void
    {
        foreach ($this->filters as [$column, $value]) {
            $name = $query->qualifyColumn($column->name());
            is_array($value) ? $query->whereIn($name, $value) : $query->where($name, $value);
        }
        if ($this->query !== null) {
            $query->where($this->query);
        }
    }
}
