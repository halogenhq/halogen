<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Relation;
use Halogen\Http\RecordForm;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\FieldPatch;
use Halogen\Schema\FormStatePatch;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\SelectOption;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Support\Arr;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;

/**
 * The form as the browser holds it when a live field changes. What a hook changes is what the page shows: a save goes by
 * the fields' own rules and conditions. In a hook of an item's field, the columns of the item are that item's, and the
 * columns of the model are the form's own. A repeater's own hook runs after each change of its items, and after their own
 * hooks.
 */
final class FormState
{
    /** @var array<string, mixed> */
    private array $set = [];

    /** @var array<string, array{disabled?: bool, hidden?: bool, options?: list<SelectOption>, required?: bool}> */
    private array $changes = [];

    /**
     * @internal
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  non-empty-list<FormLevel>  $levels  The form's own last, after the item that the hook runs in and those around it.
     */
    public function __construct(
        public readonly Operation $operation,
        private readonly RecordForm $form,
        private readonly Resource $resource,
        private array $levels,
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
        [$name, $level] = [$column->name(), $this->levelOf($column->model())];
        $field = $level->fields[$name] ?? null;
        $values = [...$level->values, ...$this->setIn($level)];

        /** @var TValue|null */
        return $field === null ? null : $this->form->read($this->resource, $field, $values[$name] ?? null, $values);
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
        $level = $this->levelOf($relation->model());
        $field = $level->fields[Str::snake($relation->name())] ?? null;
        if (! $field instanceof Repeater || $field->relation === null || $field->isJoinTable) {
            return new Collection;
        }
        $values = $level->values;
        foreach ($this->set as $path => $value) {
            if (str_starts_with($path, $level->path)) {
                Arr::set($values, substr($path, strlen($level->path)), $value);
            }
        }
        $items = [];
        foreach ($field->itemsIn($values[$field->name()] ?? null) as $item) {
            if (is_array($item) && ($form = $field->itemForm($item)) !== null) {
                $items[] = $this->form->unsaved($form, $form->values($item));
            }
        }

        /** @var Collection<int, TItem> */
        return new Collection($items);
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
        $level = $this->levelOf($column->model());
        $field = $level->fields[$column->name()] ?? null;
        if ($field !== null && $field->isSetOn($this->operation)) {
            $this->set[$level->path.$column->name()] = $this->form->shown($this->resource, $field, $value);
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

    /** @internal The hook that runs next is of the list that holds the item. */
    public function leaveItem(): void
    {
        if (count($this->levels) > 1) {
            $this->levels = array_slice($this->levels, 1);
        }
    }

    /** @internal */
    public function patch(): FormStatePatch
    {
        return new FormStatePatch(
            fields: $this->changes === [] ? Absent::Property : new Map(array_map(fn (array $change): FieldPatch => new FieldPatch(...$change), $this->changes)),
            state: $this->set === [] ? Absent::Property : new Map($this->set),
        );
    }

    /**
     * @param  Column<Model|Input, mixed>  $column
     * @param  array{disabled?: bool, hidden?: bool, options?: list<SelectOption>, required?: bool}  $change
     */
    private function change(Column $column, array $change): self
    {
        $level = $this->levelOf($column->model());
        if (isset($level->fields[$column->name()])) {
            $path = $level->path.$column->name();
            $this->changes[$path] = [...$this->changes[$path] ?? [], ...$change];
        }

        return $this;
    }

    /** @param class-string<Model|Input> $model */
    private function levelOf(string $model): FormLevel
    {
        return array_find($this->levels, fn (FormLevel $level): bool => $level->item === $model) ?? $this->levels[count($this->levels) - 1];
    }

    /** @return array<string, mixed> */
    private function setIn(FormLevel $level): array
    {
        $set = [];
        foreach (array_keys($level->fields) as $name) {
            if (array_key_exists($level->path.$name, $this->set)) {
                $set[$name] = $this->set[$level->path.$name];
            }
        }

        return $set;
    }
}
