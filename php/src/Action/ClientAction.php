<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Eloquent\Column;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\Action;
use Halogen\Schema\Derive;
use Halogen\Schema\FormAction;
use Halogen\Schema\FormTransformCopy;
use Halogen\Schema\FormTransformSet;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;

/** An action of a form that the browser runs alone. */
final class ClientAction extends Trigger implements Item
{
    private function __construct(private readonly string $name, private readonly FormTransformCopy|FormTransformSet $transform) {}

    /**
     * Sets a field from another's value, as if the user had typed it.
     *
     * @param  Column<Model|Input, mixed>  $column
     * @param  Column<Model|Input, mixed>  $from
     */
    public static function set(string $label, Column $column, Column $from, Derive $using): self
    {
        return new self($label, new FormTransformSet($column->name(), $from->name(), $using));
    }

    /**
     * Copies a field's value to the clipboard.
     *
     * @param  Column<Model|Input, mixed>  $column
     */
    public static function copy(string $label, Column $column): self
    {
        return new self($label, new FormTransformCopy($column->name()));
    }

    /** @internal */
    public function toSchema(): FormAction
    {
        return new FormAction(new Action(
            $this->label ?? Words::text($this->name),
            (new Name($this->name))->id(),
            requiresConfirmation: false,
            badge: $this->countBadge ?? Absent::Property,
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
