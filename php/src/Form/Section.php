<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\FormAction;
use Halogen\Action\Item;
use Halogen\Action\SaveSectionAction;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Section as Schema;

/** Groups fields under a heading. */
final class Section extends Layout
{
    use HoldsComponents, TakesInlineLabel, TakesLayoutColumns, TakesPlace;

    private string|Absent $description = Absent::Property;

    private Icon|CustomIcon|Absent $icon = Absent::Property;

    private true|Absent $aside = Absent::Property;

    private true|Absent $compact = Absent::Property;

    private true|Absent $secondary = Absent::Property;

    private true|Absent $collapsible = Absent::Property;

    private true|Absent $collapsed = Absent::Property;

    private true|Absent $persistCollapsed = Absent::Property;

    private false|Absent $grow = Absent::Property;

    /** @var list<Item|class-string<FormAction<*>>> */
    private array $headerActions = [];

    /** @var list<Item|class-string<FormAction<*>>> */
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

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /** Puts the heading beside the fields, where the container has room for both. */
    public function aside(): self
    {
        $this->aside = true;

        return $this;
    }

    /** Draws it with less space around its fields. */
    public function compact(): self
    {
        $this->compact = true;

        return $this;
    }

    /** Draws it as a part of what holds it, such as a section in a section. */
    public function secondary(): self
    {
        $this->secondary = true;

        return $this;
    }

    public function collapsible(): self
    {
        $this->collapsible = true;

        return $this;
    }

    /** Starts it folded, for the user to open. */
    public function collapsed(): self
    {
        $this->collapsed = true;

        return $this->collapsible();
    }

    /** Keeps it folded or open as the user left it, in their browser. */
    public function persistCollapsed(): self
    {
        $this->persistCollapsed = true;

        return $this->collapsible();
    }

    /** Keeps it as wide as its content in a Flex, beside what takes the rest. */
    public function withoutGrow(): self
    {
        $this->grow = false;

        return $this;
    }

    /** @param list<Item|class-string<FormAction<*>>> $actions Beside the heading. */
    public function headerActions(array $actions): self
    {
        $this->headerActions = $actions;

        return $this;
    }

    /** @param list<Item|class-string<FormAction<*>>> $actions Under the fields, such as `SaveSectionAction::make()`. */
    public function footerActions(array $actions): self
    {
        $this->footerActions = $actions;

        return $this;
    }

    public function actions(): array
    {
        return [...$this->headerActions, ...$this->footerActions];
    }

    public function misuses(): array
    {
        return array_any($this->headerActions, fn (Item|string $action): bool => $action instanceof SaveSectionAction)
            ? ["the section [{$this->heading}] saves itself from its header: move SaveSectionAction to its footer."]
            : [];
    }

    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            children: $children,
            heading: $this->heading,
            visibility: $this->shown->toSchema(),
            aside: $this->aside,
            collapsed: $this->collapsed,
            collapsible: $this->collapsible,
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            columns: $this->columns ?? Absent::Property,
            compact: $this->compact,
            description: $this->description,
            footerActions: $form->actions($this->footerActions),
            grow: $this->grow,
            headerActions: $form->formActions($this->headerActions),
            icon: $this->icon,
            inlineLabel: $this->inlineLabel,
            persistCollapsed: $this->persistCollapsed,
            secondary: $this->secondary,
        );
    }
}
