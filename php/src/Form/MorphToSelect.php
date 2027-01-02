<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Relation;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\Expr;
use Halogen\Schema\FusedGroup;
use Halogen\Schema\Operation;
use Halogen\Schema\Visibility;
use Halogen\Support\Responsive;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;

/** Chooses the record of a polymorphic relation: its type, then one of that type's records. */
final class MorphToSelect implements FormComponent
{
    use TakesPlace;

    private string $label;

    private string|Markdown|null $helperText = null;

    private string|Markdown|null $hint = null;

    private function __construct(private readonly Select $type, private readonly MorphKey $key, string $relation)
    {
        $this->label(Words::column($relation));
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

    /** Shown under the two selects. */
    public function helperText(string|Markdown $text): self
    {
        $this->helperText = $text;

        return $this;
    }

    /** A short note under the label. */
    public function hint(string|Markdown $hint): self
    {
        $this->hint = $hint;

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

    /**
     * @internal
     *
     * @return array{Select, MorphKey}
     */
    public function fields(): array
    {
        return [$this->type, $this->key];
    }

    /** @internal */
    public function hideWithin(Shown $outer): void
    {
        array_map(fn (Field $field) => $field->hideWithin($outer), $this->fields());
    }

    /** @internal */
    public function toSchema(ShownForm $form): ?FusedGroup
    {
        $children = $form->draw($this->fields());
        if ($children === []) {
            return null;
        }
        $key = $this->key->base();

        return new FusedGroup(
            children: $children,
            label: $this->label,
            visibility: new Visibility($key->hiddenOn, $key->hiddenWhen, $key->visibleWhen),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            helperText: is_string($this->helperText) ? $this->helperText : Absent::Property,
            helperTextHtml: $this->helperText instanceof Markdown ? $this->helperText->toHtml() : Absent::Property,
            hint: is_string($this->hint) ? $this->hint : Absent::Property,
            hintHtml: $this->hint instanceof Markdown ? $this->hint->toHtml() : Absent::Property,
            columnStart: $this->columnStart,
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
