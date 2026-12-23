<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\BuiltinComponent;

/** Arranges fields, or shows something beside them. */
abstract class Layout implements FormComponent
{
    use TakesVisibility;

    /** @internal */
    final public function fields(): array
    {
        return array_merge([], ...array_map(fn (Field|FormComponent $component): array => $component instanceof Field ? [$component] : $component->fields(), $this->components()));
    }

    /** @internal */
    final public function hideWithin(Shown $outer): void
    {
        $this->shown->within($outer);
        foreach ($this->components() as $component) {
            $component->hideWithin($this->shown);
        }
    }

    /** @internal */
    final public function toSchema(ShownForm $form): ?BuiltinComponent
    {
        $children = $form->shows($this->shown) ? $form->draw($this->components()) : null;

        return $children === null || $children === [] && $this->components() !== [] ? null : $this->draw($children);
    }

    /**
     * @internal
     *
     * @return list<Field|FormComponent>
     */
    public function components(): array
    {
        return [];
    }

    /**
     * What it can't do as it's declared, for the boot check.
     *
     * @internal
     *
     * @return list<string>
     */
    public function misuses(): array
    {
        return [];
    }

    /**
     * @internal
     *
     * @param  list<BuiltinComponent>  $children  Those that the user sees.
     */
    abstract protected function draw(array $children): BuiltinComponent;
}
