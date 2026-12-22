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
        return new ColumnBase($this->label(), $this->name(), searchable: false, sortable: false, toggleable: false, card: $card);
    }

    public function visibleFor(string $ability): static
    {
        $this->ability = $ability;

        return $this;
    }
}
