<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\BuiltinColumn;
use Halogen\Schema\CardRole;
use Halogen\Schema\ColumnBase;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;

abstract class Column
{
    public private(set) ?string $ability = null;

    /** Whether the list's search looks in the column. */
    public protected(set) bool $isSearchable = false;

    public private(set) bool $isSortable = false;

    /** @internal */
    public private(set) bool $isToggledHidden = false;

    private bool $isToggleable = false;

    private ?string $label = null;

    protected ?Alignment $alignment = null;

    /** @param ModelColumn<Model, mixed>|RelatedColumn<*, mixed> $column */
    final protected function __construct(public readonly ModelColumn|RelatedColumn $column) {}

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    /** @internal */
    abstract public function toSchema(CardRole|Absent $card): BuiltinColumn;

    /** The column's name on the wire, where `author__name` is the author's name. */
    public function name(): string
    {
        return $this->column instanceof RelatedColumn ? "{$this->column->relation()}__{$this->column->name()}" : $this->column->name();
    }

    /** Replaces the label that the column's name gives. */
    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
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

    /**
     * What the column asks for that it can't have, for the boot check.
     *
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return [];
    }

    protected function base(CardRole|Absent $card): ColumnBase
    {
        return new ColumnBase(
            $this->label ?? (new Name($this->column instanceof RelatedColumn ? $this->column->relation() : $this->column->name()))->label(),
            $this->name(),
            searchable: $this->isSearchable,
            sortable: $this->isSortable,
            toggleable: $this->isToggleable,
            alignment: $this->alignment ?? Absent::Property,
            card: $card,
            toggledHiddenByDefault: $this->isToggledHidden ? true : Absent::Property,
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
        $cast = $this->column instanceof RelatedColumn ? null : ModelCast::of(new ($this->column->model()), $this->column->name());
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
