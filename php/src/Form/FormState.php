<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Http\RecordForm;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\FieldPatch;
use Halogen\Schema\FormStatePatch;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\SelectOption;
use Illuminate\Database\Eloquent\Model;

/**
 * The form as the browser holds it when a live field changes. What a hook changes is what the page shows: a save goes by
 * the fields' own rules and conditions.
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
     * @param  array<string, Field>  $fields  Those that the user sees.
     * @param  array<string, mixed>  $values
     */
    public function __construct(
        public readonly Operation $operation,
        private readonly RecordForm $form,
        private readonly Resource $resource,
        private readonly array $fields,
        private readonly array $values,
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
        $name = $column->name();
        $field = $this->fields[$name] ?? null;
        $value = array_key_exists($name, $this->set) ? $this->set[$name] : $this->values[$name] ?? null;

        /** @var TValue|null */
        return $field === null ? null : $this->form->read($this->resource, $field, $value, [...$this->values, ...$this->set]);
    }

    /**
     * Sets the field's value, as if the user had entered it. A field that they can't change keeps its own.
     *
     * @template TValue
     *
     * @param  Column<Model|Input, TValue>  $column
     * @param  TValue|null  $value
     */
    public function set(Column $column, mixed $value): self
    {
        $field = $this->fields[$column->name()] ?? null;
        if ($field !== null && $field->writesOn($this->operation)) {
            $this->set[$column->name()] = $this->form->shown($this->resource, $field, $value);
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
        $name = $column->name();
        if (isset($this->fields[$name])) {
            $this->changes[$name] = [...$this->changes[$name] ?? [], ...$change];
        }

        return $this;
    }
}
