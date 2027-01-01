<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Item;
use Halogen\Action\SaveSectionAction;
use Halogen\Schema\Absent;
use Halogen\Schema\Actions as Schema;

/** A row of actions among a form's fields. */
final class Actions extends Layout
{
    use TakesPlace;

    /** @param list<Item|class-string<\Halogen\Action\FormAction<*, *>>> $actions */
    private function __construct(private readonly array $actions) {}

    /** @param list<Item|class-string<\Halogen\Action\FormAction<*, *>>> $actions */
    public static function make(array $actions): self
    {
        return new self($actions);
    }

    /** @internal */
    public function actions(): array
    {
        return $this->actions;
    }

    /** @internal */
    public function misuses(): array
    {
        return array_any($this->actions, fn (Item|string $action): bool => $action instanceof SaveSectionAction)
            ? ['a row of actions has no section to save: move SaveSectionAction to a section\'s footer.']
            : [];
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        $actions = $form->formActions($this->actions);

        return new Schema(
            actions: $actions instanceof Absent ? [] : $actions,
            visibility: $this->shown->toSchema(),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
        );
    }
}
