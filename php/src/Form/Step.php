<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Step as Schema;

/** One of a {@see Wizard}'s steps. The user goes past it once its fields are valid. */
final class Step extends Layout
{
    use HoldsComponents, LocksFields, TakesKey, TakesLayoutColumns;

    private string|Absent $description = Absent::Property;

    private Icon|CustomIcon|Absent $icon = Absent::Property;

    /** @var (Closure(FormState): mixed)|null */
    public private(set) ?Closure $afterValidation = null;

    private function __construct(public readonly string $label) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /**
     * Runs on the server once "Next" finds the step's fields valid, before the next step opens, and writes nothing. It
     * refuses the step with a `ValidationException`, or sets fields of the steps after it:
     *
     *     ->afterValidation(fn (FormState $state) => $state->set($meetup->capacity, 40))
     *
     * @param  Closure(FormState): mixed  $hook
     */
    public function afterValidation(Closure $hook): self
    {
        $this->afterValidation = $hook;

        return $this;
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            children: $children,
            key: $this->resolvedKey(),
            label: $this->label,
            visibility: $this->shown->toSchema(),
            columns: $this->columns ?? Absent::Property,
            description: $this->description,
            icon: $this->icon,
        );
    }
}
