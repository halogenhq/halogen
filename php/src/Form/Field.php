<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\BuiltinComponent;
use Halogen\Schema\FieldBase;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;

abstract class Field
{
    public private(set) ?string $ability = null;

    public private(set) bool $isRequired = false;

    /** @param Column<Model, mixed>|RelatedColumn<*, mixed> $column */
    final protected function __construct(public readonly Column|RelatedColumn $column) {}

    /** @return list<ValueKind> */
    abstract public function accepts(): array;

    /** @internal */
    abstract public function toSchema(): BuiltinComponent;

    /**
     * @internal
     *
     * @return list<string>
     */
    abstract public function rules(): array;

    public function required(): static
    {
        $this->isRequired = true;

        return $this;
    }

    public function visibleFor(string $ability): static
    {
        $this->ability = $ability;

        return $this;
    }

    /** The column that the field writes. */
    public function name(): string
    {
        return $this->column->name();
    }

    public function label(): string
    {
        return (new Name($this->column instanceof RelatedColumn ? $this->column->relation() : $this->column->name()))->label();
    }

    /**
     * What a create without the field's value writes.
     *
     * @internal
     *
     * @return array<string, mixed>
     */
    public function defaults(): array
    {
        return [];
    }

    protected function base(): FieldBase
    {
        return new FieldBase(
            label: $this->label(),
            name: $this->name(),
            required: $this->isRequired,
            default: $this->defaults()[$this->name()] ?? Absent::Property,
            visibleTo: $this->ability === null ? Absent::Property : true,
        );
    }

    /** What the model casts the column to. */
    protected function kind(): ?ValueKind
    {
        $cast = (new ($this->column->model()))->getCasts()[$this->column->name()] ?? null;

        return is_string($cast) ? ValueKind::ofCast($cast) : null;
    }
}
