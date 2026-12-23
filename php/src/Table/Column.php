<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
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

    public function label(): string
    {
        return (new Name($this->column instanceof RelatedColumn ? $this->column->relation() : $this->column->name()))->label();
    }

    protected function base(CardRole|Absent $card): ColumnBase
    {
        return new ColumnBase($this->label(), $this->name(), searchable: $this->isSearchable, sortable: $this->isSortable, toggleable: false, card: $card);
    }

    /** The user sorts the list by the column. A related record's needs a relation to one. */
    public function sortable(): static
    {
        $this->isSortable = true;

        return $this;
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
