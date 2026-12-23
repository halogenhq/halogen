<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Eloquent\Column;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\Action as Schema;
use Halogen\Schema\Derive;
use Halogen\Schema\FormAction as FormSchema;
use Halogen\Schema\FormTransformCopy;
use Halogen\Schema\FormTransformSet;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;

/** An action that the browser runs alone, on the values of the form that shows it. The server never hears of it. */
final class ClientAction extends Trigger
{
    private function __construct(private readonly string $name, private readonly FormTransformCopy|FormTransformSet $transform) {}

    /**
     * Copies a field's value to the clipboard. The name labels the action until `label()` does, as `copy-email` reads
     * "Copy email".
     *
     * @param  Column<Model|Input, mixed>  $field
     */
    public static function copy(string $name, Column $field): self
    {
        return new self($name, new FormTransformCopy($field->name()));
    }

    /**
     * Sets a field from another one's value, as if the user had typed it.
     *
     * @param  Column<Model|Input, mixed>  $field
     * @param  Column<Model|Input, mixed>  $from
     */
    public static function set(string $name, Column $field, Column $from, Derive $using): self
    {
        return new self($name, new FormTransformSet($field->name(), $from->name(), $using));
    }

    /** @internal */
    public function toSchema(): FormSchema
    {
        return new FormSchema(new Schema(
            $this->label ?? Words::text((new Name($this->name))->label()),
            (new Name($this->name))->id(),
            requiresConfirmation: false,
            color: $this->color ?? Absent::Property,
            icon: $this->icon ?? Absent::Property,
            iconPosition: $this->iconPosition ?? Absent::Property,
            labeledFrom: $this->labeledFrom ?? Absent::Property,
            outlined: $this->isOutlined ?: Absent::Property,
            size: $this->size ?? Absent::Property,
            tooltip: $this->tooltip ?? Absent::Property,
            view: $this->view ?? Absent::Property,
        ), $this->transform);
    }

    /**
     * @internal
     *
     * @return list<string> The fields that it reads or sets.
     */
    public function fields(): array
    {
        return $this->transform instanceof FormTransformSet ? [$this->transform->field, $this->transform->from] : [$this->transform->field];
    }
}
