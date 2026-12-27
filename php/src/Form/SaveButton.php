<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\I18n\Words;
use Halogen\Schema\Expr;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\SaveButton as Schema;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;

/**
 * A button beside a form's own save, which saves the form with some of its fields set:
 *
 *     SaveButton::make('publish')->set($article->status, Status::Published)
 *
 * The server sets the values, under each field's own rules and access. A user who may not change one of the fields gets no
 * button, nor does one whose form holds the values already.
 */
final class SaveButton
{
    private ?string $label = null;

    /** @var array<string, mixed> */
    private array $values = [];

    /** @internal */
    public readonly Shown $shown;

    private function __construct(public readonly string $name)
    {
        $this->shown = new Shown;
    }

    /** Takes the name that a save's `?_button=` gives. The label is its words, as "Publish" for `publish`, without a `label()`. */
    public static function make(string $name): self
    {
        return new self($name);
    }

    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /**
     * Sets a field of the form as the button saves it. Call it once for each field.
     *
     * @template TValue
     *
     * @param  Column<Model|Input, TValue>  $column
     * @param  TValue|null  $value
     */
    public function set(Column $column, mixed $value): self
    {
        $this->values[$column->name()] = $value;

        return $this;
    }

    /** Offers the button only to the users whom the policy's method allows. */
    public function visibleFor(string $ability): self
    {
        $this->shown->for($ability);

        return $this;
    }

    /** Leaves the button out of those pages. */
    public function hiddenOn(Operation ...$operations): self
    {
        $this->shown->hideOn(...$operations);

        return $this;
    }

    /** Offers the button only while the condition holds over the form as it stands. */
    public function visibleWhen(Expr $condition): self
    {
        $this->shown->showWhen($condition);

        return $this;
    }

    /** Hides the button while the condition holds over the form as it stands. */
    public function hiddenWhen(Expr $condition): self
    {
        $this->shown->hideWhen($condition);

        return $this;
    }

    /**
     * @internal
     *
     * @return list<string> The fields that it sets.
     */
    public function names(): array
    {
        return array_map(strval(...), array_keys($this->values));
    }

    /** @internal */
    public function showsOn(Operation $operation, FormValues $values): bool
    {
        return ! in_array($operation, $this->shown->hiddenOn, true)
            && ($this->shown->visibleWhen === null || Condition::holds($this->shown->visibleWhen, $values))
            && ($this->shown->hiddenWhen === null || ! Condition::holds($this->shown->hiddenWhen, $values));
    }

    /**
     * What it sets, as the fields submit it.
     *
     * @internal
     *
     * @param  array<string, Field>  $fields  By name, each field that it sets among them.
     * @return array<string, mixed>
     */
    public function values(array $fields): array
    {
        $values = [];
        foreach ($this->values as $name => $value) {
            $values[$name] = $value === null ? null : $fields[$name]->submitted($value);
        }

        return $values;
    }

    /**
     * @internal
     *
     * @param  array<string, Field>  $fields
     */
    public function toSchema(array $fields): Schema
    {
        return new Schema(
            label: $this->label ?? Words::text((new Name($this->name))->label()),
            name: $this->name,
            values: new Map($this->values($fields)),
            visibility: $this->shown->toSchema(),
        );
    }
}
