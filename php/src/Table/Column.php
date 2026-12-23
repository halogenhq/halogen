<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\BuiltinColumn;
use Halogen\Schema\CardRole;
use Halogen\Schema\ColumnBase;
use Halogen\Schema\ContainerSize;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;

abstract class Column
{
    public private(set) ?string $ability = null;

    /** Whether the list's search looks in the column. */
    public protected(set) bool $isSearchable = false;

    public protected(set) bool $isSortable = false;

    /** @internal */
    public private(set) bool $isHidden = false;

    /** @internal */
    public private(set) bool $isToggledHidden = false;

    private bool $isToggleable = false;

    private ?string $label = null;

    protected ?Alignment $alignment = null;

    private ?string $width = null;

    private ?ContainerSize $visibleFrom = null;

    private ?string $headerTooltip = null;

    /** @param ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed $column */
    final protected function __construct(public readonly ModelColumn|RelatedColumn|Aggregate|Computed $column) {}

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    /** @internal */
    abstract public function toSchema(CardRole|Absent $card): BuiltinColumn;

    /** The column's name on the wire, where `author__name` is the author's name. */
    public function name(): string
    {
        return $this->column instanceof RelatedColumn ? "{$this->column->relation()}__{$this->column->name()}" : $this->column->name();
    }

    /**
     * The columns that a sort by this one orders by, in turn.
     *
     * @internal
     *
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate>
     */
    public function sortColumns(): array
    {
        return $this->isSortable && ! $this->column instanceof Computed ? [$this->column] : [];
    }

    /**
     * The columns that the list's search looks in for this one.
     *
     * @internal
     *
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    public function searchColumns(): array
    {
        return $this->isSearchable && ! $this->column instanceof Computed && ! $this->column instanceof Aggregate ? [$this->column] : [];
    }

    /**
     * What the column's setters contradict.
     *
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return array_keys(array_filter([
            "can't be sortable(), since PHP computes it. Name the columns that order it with sortableBy()." => $this->isSortable && $this->column instanceof Computed && $this->sortColumns() === [],
            "can't be searchable(), since PHP computes it. Name the columns to look in with searchableBy()." => $this->isSearchable && $this->column instanceof Computed && $this->searchColumns() === [],
            "can't be searchable(), since the database computes it." => $this->isSearchable && $this->column instanceof Aggregate,
            "can't be sortable(). Of what the database computes, a list sorts by a count alone." => $this->isSortable && $this->column instanceof Aggregate && $this->column->function !== AggregateFunction::Count,
        ]));
    }

    /** Replaces the label that the column's name gives. */
    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
    }

    /** @internal */
    public function shownLabel(): string
    {
        return $this->label ?? (new Name($this->column instanceof RelatedColumn ? $this->column->relation() : $this->column->name()))->label();
    }

    /** The user sorts the list by the column. A related record's needs a relation to one. */
    public function sortable(): static
    {
        $this->isSortable = true;

        return $this;
    }

    /** The user shows or hides the column. */
    public function toggleable(): static
    {
        $this->isToggleable = true;

        return $this;
    }

    /** Leaves the column out until the user shows it. */
    public function toggleableHiddenByDefault(): static
    {
        $this->isToggleable = $this->isToggledHidden = true;

        return $this;
    }

    public function alignment(Alignment $alignment): static
    {
        $this->alignment = $alignment;

        return $this;
    }

    /** The CSS width, as in `40%` or `12rem`. */
    public function width(string $width): static
    {
        $this->width = $width;

        return $this;
    }

    /** Hides the column while the table is narrower. */
    public function visibleFrom(ContainerSize $size): static
    {
        $this->visibleFrom = $size;

        return $this;
    }

    public function headerTooltip(string $tooltip): static
    {
        $this->headerTooltip = $tooltip;

        return $this;
    }

    /** Leaves the column out for everyone, and out of the list's search, sort and filters. */
    public function hidden(): static
    {
        $this->isHidden = true;

        return $this;
    }

    protected function base(CardRole|Absent $card): ColumnBase
    {
        return new ColumnBase(
            $this->shownLabel(),
            $this->name(),
            searchable: $this->isSearchable,
            sortable: $this->isSortable,
            toggleable: $this->isToggleable,
            alignment: $this->alignment ?? Absent::Property,
            card: $card,
            headerTooltip: $this->headerTooltip ?? Absent::Property,
            toggledHiddenByDefault: $this->isToggledHidden ? true : Absent::Property,
            visibleFrom: $this->visibleFrom ?? Absent::Property,
            width: $this->width ?? Absent::Property,
        );
    }

    /**
     * One wire object for each value. An array's key can't be a boolean, and PHP turns the digits of a text into a number.
     *
     * @template TShown
     * @template TObject of object
     *
     * @param  array<TShown>  $shown
     * @param  callable(mixed, TShown): TObject  $make
     * @return list<TObject>|Absent
     */
    protected function byValue(array $shown, callable $make): array|Absent
    {
        $cast = $this->column instanceof ModelColumn ? $this->column->cast() : null;
        $kind = $cast === null ? null : ValueKind::ofCast($cast);
        $values = array_map(fn (int|string $key): mixed => match ($kind) {
            ValueKind::Boolean => (bool) $key,
            ValueKind::Text => ModelCast::isIntegerEnum((string) $cast) ? $key : (string) $key,
            default => $key,
        }, array_keys($shown));

        return $shown === [] ? Absent::Property : array_map($make, $values, array_values($shown));
    }

    /**
     * The column for a user who sees it, and from whom a search or a sort would still tell what it withholds.
     *
     * @internal
     */
    public function withoutQuery(): static
    {
        $column = clone $this;
        $column->isSearchable = $column->isSortable = false;

        return $column;
    }

    public function visibleFor(string $ability): static
    {
        $this->ability = $ability;

        return $this;
    }
}
