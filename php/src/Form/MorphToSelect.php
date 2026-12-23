<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Relation;
use Halogen\Schema\Absent;
use Halogen\Schema\Expr;
use Halogen\Schema\FusedGroup;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\Visibility;
use Halogen\Support\Name;
use Halogen\Support\Responsive;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;

/** Chooses the record of a polymorphic relation: its type, then one of that type's records. */
final class MorphToSelect implements FormComponent
{
    private string $label;

    /** @var Map<'full'|int>|null */
    private ?Map $columnSpan = null;

    /** @var Map<int>|null */
    private ?Map $columnStart = null;

    /** @var Map<int>|null */
    private ?Map $columnOrder = null;

    private function __construct(private readonly Select $type, private readonly MorphKey $key, string $relation)
    {
        $label = (new Name($relation))->label();
        $this->type->label("{$label} type");
        $this->label($label);
    }

    /**
     * @param  Relation<MorphTo<covariant Model, covariant Model>>  $relation
     * @param  list<MorphType<*>>  $types  The models that the relation may lead to. A write takes no other.
     */
    public static function make(Relation $relation, array $types): self
    {
        [$model, $typeColumn, $keyColumn] = $relation->morphColumns();
        $select = new self(Select::make(new Column($model, $typeColumn)), MorphKey::make(new Column($model, $keyColumn)), $relation->name());
        foreach ($types as $type) {
            $select->type->options([$type->name() => $type->resolvedLabel()]);
            $select->key->types[$type->name()] = $type->offered();
        }
        // The record takes two thirds of the row.
        $select->key->columnSpan(2);
        $select->key->typeName = $typeColumn;
        $select->key->typeAttribute = $select->type->attribute();

        return $select;
    }

    public function label(string $label): self
    {
        $this->label = $label;
        $this->key->label($label);

        return $this;
    }

    public function placeholder(string $placeholder): self
    {
        $this->key->placeholder($placeholder);

        return $this;
    }

    /** Writes null for both columns while the user chooses nothing, where they take it. */
    public function nullable(): self
    {
        $this->type->nullable();
        $this->type->pairWith($this->key);
        $this->key->isNullable = true;

        return $this;
    }

    public function required(): self
    {
        return $this->both(fn (Field $field) => $field->required());
    }

    public function requiredOn(Operation ...$operations): self
    {
        return $this->both(fn (Field $field) => $field->requiredOn(...$operations));
    }

    public function requiredWhen(Expr $condition): self
    {
        return $this->both(fn (Field $field) => $field->requiredWhen($condition));
    }

    public function readOnly(): self
    {
        return $this->both(fn (Field $field) => $field->readOnly());
    }

    public function disabled(): self
    {
        return $this->both(fn (Field $field) => $field->disabled());
    }

    public function disabledOn(Operation ...$operations): self
    {
        return $this->both(fn (Field $field) => $field->disabledOn(...$operations));
    }

    public function disabledWhen(Expr $condition): self
    {
        return $this->both(fn (Field $field) => $field->disabledWhen($condition));
    }

    public function hiddenOn(Operation ...$operations): self
    {
        return $this->both(fn (Field $field) => $field->hiddenOn(...$operations));
    }

    public function hiddenWhen(Expr $condition): self
    {
        return $this->both(fn (Field $field) => $field->hiddenWhen($condition));
    }

    public function visibleWhen(Expr $condition): self
    {
        return $this->both(fn (Field $field) => $field->visibleWhen($condition));
    }

    public function visibleFor(string $ability): self
    {
        return $this->both(fn (Field $field) => $field->visibleFor($ability));
    }

    public function visibleOn(Operation ...$operations): self
    {
        return $this->both(fn (Field $field) => $field->visibleOn(...$operations));
    }

    public function editableFor(string $ability): self
    {
        return $this->both(fn (Field $field) => $field->editableFor($ability));
    }

    public function columnSpan(int $columns): self
    {
        $this->columnSpan = Responsive::counts($columns);

        return $this;
    }

    public function columnSpanFull(): self
    {
        $this->columnSpan = new Map(['default' => 'full']);

        return $this;
    }

    /** @param int|array<string, int> $start One column, or one by the container's size, as in `['default' => 1, 'xl' => 2]`. */
    public function columnStart(int|array $start): self
    {
        $this->columnStart = Responsive::counts($start);

        return $this;
    }

    /** @param int|array<string, int> $order One place, or one by the container's size, as in `['default' => 0, 'xl' => -1]`. */
    public function columnOrder(int|array $order): self
    {
        $this->columnOrder = Responsive::counts($order);

        return $this;
    }

    /**
     * @internal
     *
     * @return array{Select, MorphKey}
     */
    public function fields(): array
    {
        return [$this->type, $this->key];
    }

    /**
     * @internal
     *
     * @param  non-empty-list<Field>  $fields
     */
    public function toSchema(array $fields): FusedGroup
    {
        $key = $this->key->base();

        return new FusedGroup(
            children: array_map(fn (Field $field) => $field->toSchema(), $fields),
            label: $this->label,
            visibility: new Visibility($key->hiddenOn, $key->hiddenWhen, $key->visibleWhen),
            columnOrder: $this->columnOrder ?? Absent::Property,
            columnSpan: $this->columnSpan ?? Absent::Property,
            columnStart: $this->columnStart ?? Absent::Property,
            columns: Responsive::columns(3),
        );
    }

    /** @param callable(Field): Field $configure */
    private function both(callable $configure): self
    {
        array_map($configure, $this->fields());

        return $this;
    }
}
