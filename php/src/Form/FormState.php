<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Http\RecordForm;
use Halogen\Resource;
use Halogen\Schema\FormStatePatch;
use Halogen\Schema\Operation;
use Halogen\Schema\SelectOption;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;
use LogicException;

/**
 * The form as the browser holds it when a live field changes, or one item of a repeater. What a hook changes is what the
 * page shows: a save goes by the fields' own rules and conditions. The hook of an item's field has the fields of that item
 * alone, and that of a related record's field the form around the record too. A repeater's own hook runs after each change
 * of its items, and after their own hooks. A value that a hook sets runs no other.
 */
final class FormState
{
    /**
     * @internal
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function __construct(
        public readonly Operation $operation,
        private readonly RecordForm $form,
        private readonly Resource $resource,
        private readonly FormLevel $level,
        private readonly StateChanges $changes = new StateChanges,
    ) {}

    /**
     * The field's value as the model gives it. Null where it's blank or invalid, or the user doesn't see the field.
     *
     * @template TValue
     *
     * @param  Column<Model|Input, TValue>  $column
     * @return TValue|null
     */
    public function get(Column $column): mixed
    {
        [$name, $level] = [$column->name(), $this->levelOf($column)];
        $field = $level->fields[$name] ?? null;
        $values = $this->valuesOf($level);

        /** @var TValue|null */
        return $field === null ? null : $this->form->read($this->resource, $field, $this->changes->listed($level->path.$name, $values[$name] ?? null), $values);
    }

    /**
     * The items of a `Repeater::hasMany()` in their order, each an unsaved record of what its fields hold:
     *
     *     $state->items($order->items)->sum(fn (OrderItem $item): float => $item->quantity * $item->price)
     *
     * A field that is blank or invalid is null, as is one that the user doesn't see.
     *
     * @template TItem of Model
     *
     * @param  Relation<HasMany<TItem, covariant Model>>  $relation
     * @return Collection<int, TItem>
     */
    public function items(Relation $relation): Collection
    {
        $level = $this->levelOf($relation);
        $field = self::repeater($level, $relation);
        $items = [];
        if ($field === null || $field->relation === null) {
            return new Collection;
        }
        foreach ($this->itemsOf($level, $field) as $item) {
            if (is_array($item) && ($form = $field->itemForm($item)) !== null) {
                $items[] = $this->form->unsaved($form, $form->values($item));
            }
        }

        /** @var Collection<int, TItem> */
        return new Collection($items);
    }

    /**
     * Runs a closure on each item of a `Repeater::hasMany()`, in their order, with the item's own state and its columns, as
     * the hook of an item's field has them:
     *
     *     $state->eachItem($order->items, fn (FormState $line, Columns $item) => $line->set($item->price, $prices[$line->get($item->product_id)]))
     *
     * The items keep what the closure leaves alone, and no other hook runs.
     *
     * @template TItem of Model
     *
     * @param  Relation<HasMany<TItem, covariant Model>>  $relation
     * @param  Closure(self, Columns<TItem>): mixed  $each
     */
    public function eachItem(Relation $relation, Closure $each): self
    {
        foreach ($this->itemStates($relation) as $state) {
            $each($state, $state->recordColumns($relation));
        }

        return $this;
    }

    /**
     * As `eachItem()` does, for a `Repeater::make()`, by its column and the class of its items:
     *
     *     $state->eachItemIn($meetup->speakers, Speaker::class, fn (FormState $line, Columns $speaker) => $line->set($speaker->topic, null))
     *
     * @template TItem of Input
     *
     * @param  Column<Model|Input, array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     * @param  class-string<TItem>  $item
     * @param  Closure(self, Columns<TItem>): mixed  $each
     */
    public function eachItemIn(Column $column, string $item, Closure $each): self
    {
        foreach ($this->itemStates($column) as $state) {
            $each($state, $state->inputColumns($column, $item));
        }

        return $this;
    }

    /**
     * Adds an item at the end of a `Repeater::hasMany()`, and runs a closure on it as `eachItem()` does:
     *
     *     $state->addItem($order->items, fn (FormState $line, Columns $item) => $line->set($item->product_id, $product->id))
     *
     * It starts at its fields' defaults, as an item that the user adds does. False where the list already holds its
     * `maxItems()`, or the user can't change it.
     *
     * @template TItem of Model
     *
     * @param  Relation<HasMany<TItem, covariant Model>>  $relation
     * @param  (Closure(self, Columns<TItem>): mixed)|null  $fill
     */
    public function addItem(Relation $relation, ?Closure $fill = null): bool
    {
        $added = $this->added($relation);
        if ($added !== null && $fill !== null) {
            $fill($added, $added->recordColumns($relation));
        }

        return $added !== null;
    }

    /**
     * As `addItem()` does, for a `Repeater::make()`, by its column and the class of its items.
     *
     * @template TItem of Input
     *
     * @param  Column<Model|Input, array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     * @param  class-string<TItem>  $item
     * @param  (Closure(self, Columns<TItem>): mixed)|null  $fill
     */
    public function addItemIn(Column $column, string $item, ?Closure $fill = null): bool
    {
        $added = $this->added($column);
        if ($added !== null && $fill !== null) {
            $fill($added, $added->inputColumns($column, $item));
        }

        return $added !== null;
    }

    /**
     * Removes each item of a `Repeater::hasMany()` for which a closure is true, which takes what that of `eachItem()` does:
     *
     *     $state->removeItems($order->items, fn (FormState $line, Columns $item): bool => $line->get($item->quantity) === 0)
     *
     * A save checks the list's `minItems()` and what the user may delete, as for an item that they delete. A list that the
     * user can't change keeps its items.
     *
     * @template TItem of Model
     *
     * @param  Relation<HasMany<TItem, covariant Model>>  $relation
     * @param  Closure(self, Columns<TItem>): bool  $when
     */
    public function removeItems(Relation $relation, Closure $when): self
    {
        foreach ($this->itemStates($relation) as $index => $state) {
            if ($when($state, $state->recordColumns($relation))) {
                $this->remove($relation, $index);
            }
        }

        return $this;
    }

    /**
     * As `removeItems()` does, for a `Repeater::make()`, by its column and the class of its items.
     *
     * @template TItem of Input
     *
     * @param  Column<Model|Input, array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     * @param  class-string<TItem>  $item
     * @param  Closure(self, Columns<TItem>): bool  $when
     */
    public function removeItemsIn(Column $column, string $item, Closure $when): self
    {
        foreach ($this->itemStates($column) as $index => $state) {
            if ($when($state, $state->inputColumns($column, $item))) {
                $this->remove($column, $index);
            }
        }

        return $this;
    }

    /**
     * Sets the field's value, as if the user had entered it. One that they can't change keeps its own, but a read-only
     * field shows it, and a save leaves it out all the same.
     *
     * @template TValue
     *
     * @param  Column<Model|Input, TValue>  $column
     * @param  TValue|null  $value
     */
    public function set(Column $column, mixed $value): self
    {
        $level = $this->levelOf($column);
        $field = $level->fields[$column->name()] ?? null;
        if ($field !== null && $this->isOpen($level, $field)) {
            $this->changes->set($level->path.$column->name(), $this->form->shown($this->resource, $field, $value));
        }

        return $this;
    }

    /**
     * Narrows what a select offers. A save still takes any of the select's own options.
     *
     * @param  Column<Model|Input, mixed>  $column
     * @param  array<string>  $options  Each option's label, by its value.
     */
    public function setOptions(Column $column, array $options): self
    {
        return $this->change($column, ['options' => array_map(
            fn (string $label, int|string $value): SelectOption => new SelectOption($label, (string) $value),
            array_values($options),
            array_keys($options),
        )]);
    }

    /** @param Column<Model|Input, mixed> $column */
    public function setHidden(Column $column, bool $isHidden): self
    {
        return $this->change($column, ['hidden' => $isHidden]);
    }

    /** @param Column<Model|Input, mixed> $column */
    public function setDisabled(Column $column, bool $isDisabled): self
    {
        return $this->change($column, ['disabled' => $isDisabled]);
    }

    /** @param Column<Model|Input, mixed> $column */
    public function setRequired(Column $column, bool $isRequired): self
    {
        return $this->change($column, ['required' => $isRequired]);
    }

    /**
     * The state of another level, after what the hooks changed.
     *
     * @internal
     */
    public function at(FormLevel $level): self
    {
        return new self($this->operation, $this->form, $this->resource, $level, $this->changes);
    }

    /** @internal */
    public function patch(): FormStatePatch
    {
        return $this->changes->toPatch();
    }

    /**
     * @param  Column<Model|Input, mixed>  $column
     * @param  array{disabled?: bool, hidden?: bool, options?: list<SelectOption>, required?: bool}  $change
     */
    private function change(Column $column, array $change): self
    {
        $level = $this->levelOf($column);
        if (isset($level->fields[$column->name()])) {
            $this->changes->show($level->path.$column->name(), $change);
        }

        return $this;
    }

    /**
     * Each item of a repeater as the hook of its field has it, by what the changes name it.
     *
     * @param  Relation<*>|Column<Model|Input, mixed>  $list
     * @return array<int|string, self>
     */
    private function itemStates(Relation|Column $list): array
    {
        $around = $this->levelOf($list);
        $field = self::repeater($around, $list);
        if ($field === null) {
            return [];
        }
        $states = [];
        foreach ($this->itemsOf($around, $field) as $index => $item) {
            $form = $field->itemForm($item);
            if ($form !== null && is_array($item)) {
                $states[$index] = $this->itemState($around, $field, $form, $index, $item);
            }
        }

        return $states;
    }

    /**
     * @param  Repeater<*>  $list
     * @param  array<array-key, mixed>  $item
     */
    private function itemState(FormLevel $around, Repeater $list, ItemForm $form, int|string $index, array $item): self
    {
        $fields = array_filter($form->fields, fn (Field $field): bool => $field->showsOn($this->operation));

        return $this->at(new FormLevel(
            array_combine(array_map(fn (Field $field): string => $field->name(), $fields), $fields),
            $form->around($this->valuesOf($around)) + $form->values($item),
            $around->path.$form->path($list->name(), $index),
            $form->class,
            isOpen: $this->isOpen($around, $list),
        ));
    }

    /**
     * The columns of the record that the state is of, an item of a relation.
     *
     * @template TItem of Model
     *
     * @param  Relation<HasMany<TItem, covariant Model>>  $relation
     * @return Columns<TItem>
     */
    private function recordColumns(Relation $relation): Columns
    {
        /** @var class-string<TItem> $class */
        $class = $this->level->item ?? throw new LogicException("[{$relation->name()}] holds no item.");

        return new Columns($class);
    }

    /**
     * The columns of the item that the state is of, which a column holds.
     *
     * @template TItem of Input
     *
     * @param  Column<Model|Input, mixed>  $column
     * @param  class-string<TItem>  $item
     * @return Columns<TItem>
     */
    private function inputColumns(Column $column, string $item): Columns
    {
        if ($this->level->item !== $item) {
            throw new LogicException("The items of [{$column->name()}] are of ".class_basename($this->level->item ?? '').', not '.class_basename($item).'.');
        }

        return new Columns($item);
    }

    /** Whether the user may change the field, and each list that holds it. */
    private function isOpen(FormLevel $level, Field $field): bool
    {
        return $level->isOpen && $field->isSetOn($this->operation);
    }

    /** @param Relation<*>|Column<Model|Input, mixed> $list */
    private function added(Relation|Column $list): ?self
    {
        $around = $this->levelOf($list);
        $field = self::repeater($around, $list);
        $held = $field === null ? [] : array_keys($this->itemsOf($around, $field));
        if ($field === null || ! $this->isOpen($around, $field) || ! $field->takesItemAfter(count($held))) {
            return null;
        }
        $start = $field->startingItem($this->operation);
        $index = $this->changes->add($around->path.$field->name(), $held, $start);

        return $this->itemState($around, $field, $field->itemForms()[0], $index, $start);
    }

    /** @param Relation<*>|Column<Model|Input, mixed> $list */
    private function remove(Relation|Column $list, int|string $index): void
    {
        $around = $this->levelOf($list);
        $field = self::repeater($around, $list);
        if ($field !== null && $this->isOpen($around, $field)) {
            $this->changes->remove($around->path.$field->name(), array_keys($this->itemsOf($around, $field)), $index);
        }
    }

    /**
     * The fields that the column or the relation is of: those beside the hook's own, before the form around a related record.
     *
     * @param  Relation<*>|Column<Model|Input, mixed>  $of
     */
    private function levelOf(Relation|Column $of): FormLevel
    {
        for ($level = $this->level; $level->item !== null && $level->item !== $of->model(); $level = $level->around) {
            if ($level->around === null) {
                throw new LogicException("[{$of->name()}] is a ".($of instanceof Relation ? 'relation' : 'column').' of '.class_basename($of->model()).', and this hook has the fields of '.class_basename($this->level->item ?? '').' alone. A repeater\'s own afterStateUpdated() has the form around its items.');
            }
        }

        return $level;
    }

    /** @param Relation<*>|Column<Model|Input, mixed> $list */
    private static function repeater(FormLevel $level, Relation|Column $list): ?Repeater
    {
        $field = $level->fields[$list instanceof Relation ? Str::snake($list->name()) : $list->name()] ?? null;

        return $field instanceof Repeater && ! $field->isJoinTable ? $field : null;
    }

    /**
     * @param  Repeater<*>  $list
     * @return array<array-key, mixed>
     */
    private function itemsOf(FormLevel $level, Repeater $list): array
    {
        return $list->itemsIn($this->valuesOf($level)[$list->name()] ?? null);
    }

    /** @return array<string, mixed> The browser's values under what the hooks set. */
    private function valuesOf(FormLevel $level): array
    {
        return $this->changes->over($level->values, $level->path);
    }
}
