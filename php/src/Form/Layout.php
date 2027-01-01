<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Action;
use Halogen\Action\FormAction;
use Halogen\Action\Item;
use Halogen\Entries\Entry;
use Halogen\Schema\Component;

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
    final public function toSchema(ShownForm $form): ?Component
    {
        $children = $form->shows($this->shown) ? $form->draw($this->components()) : null;

        return $children === null || $children === [] && $this->components() !== [] ? null : $this->draw($children, $form);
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
     * The actions that it shows, which run on the form, or on an infolist's record.
     *
     * @internal
     *
     * @return list<Item|class-string<FormAction<*, *>|Action<*, *>>>
     */
    public function actions(): array
    {
        return [];
    }

    /** @internal */
    final public function isSeen(ShownForm $form): bool
    {
        return $form->shows($this->shown) && ($this->components() === [] || array_any($this->components(), fn (Field|FormComponent $component): bool => $component instanceof self || $component instanceof Entry
            ? $component->isSeen($form)
            : array_any($component instanceof Field ? [$component] : $component->fields(), fn (Field $field): bool => $form->field($field) !== null)));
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
     * Those that it shows in an infolist too, where they run on the record.
     *
     * @internal
     *
     * @return list<Item|class-string<FormAction<*, *>|Action<*, *>>>
     */
    public function recordActions(): array
    {
        return [];
    }

    /**
     * @internal
     *
     * @param  list<Component>  $children  Those that the user sees.
     */
    abstract protected function draw(array $children, ShownForm $form): Component;
}
