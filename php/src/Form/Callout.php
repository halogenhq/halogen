<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\FormAction;
use Halogen\Action\Item;
use Halogen\Action\SaveSectionAction;
use Halogen\Schema\Absent;
use Halogen\Schema\Callout as Schema;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;

/** A note beside the fields that they're filled in by. */
final class Callout extends Layout
{
    use TakesPlace;

    private string|Absent $description = Absent::Property;

    private Status|Absent $status = Absent::Property;

    private Icon|CustomIcon|Absent $icon = Absent::Property;

    private Color|CustomColor|Absent $color = Absent::Property;

    /** @var list<Item|class-string<FormAction<*, *>>> */
    private array $controlActions = [];

    /** @var list<Item|class-string<FormAction<*, *>>> */
    private array $footerActions = [];

    private function __construct(private readonly string $heading) {}

    public static function make(string $heading): self
    {
        return new self($heading);
    }

    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    /** Sets its icon and its color, which `icon()` and `color()` replace. */
    public function status(Status $status): self
    {
        $this->status = $status;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /** @param list<Item|class-string<FormAction<*, *>>> $actions At the end of the heading's row. */
    public function controlActions(array $actions): self
    {
        $this->controlActions = $actions;

        return $this;
    }

    /** @param list<Item|class-string<FormAction<*, *>>> $actions Under the description. */
    public function footerActions(array $actions): self
    {
        $this->footerActions = $actions;

        return $this;
    }

    /** @internal */
    public function actions(): array
    {
        return [...$this->controlActions, ...$this->footerActions];
    }

    /** @internal */
    public function misuses(): array
    {
        return array_any($this->actions(), fn (Item|string $action): bool => $action instanceof SaveSectionAction)
            ? ["the callout [{$this->heading}] has no fields to save: remove SaveSectionAction."]
            : [];
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            heading: $this->heading,
            visibility: $this->shown->toSchema(),
            color: $this->color,
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            controlActions: $form->formActions($this->controlActions),
            description: $this->description,
            footerActions: $form->formActions($this->footerActions),
            icon: $this->icon,
            status: $this->status,
        );
    }
}
