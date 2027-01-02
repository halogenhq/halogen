<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Action;
use Halogen\Action\FormAction;
use Halogen\Action\Item;
use Halogen\Action\SaveSectionAction;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Section as Schema;
use Halogen\Support\Name;

/** Groups fields under a heading. */
final class Section extends Layout
{
    use HoldsComponents, LocksFields, TakesInlineLabel, TakesLayoutColumns, TakesPlace;

    private string|Absent $description = Absent::Property;

    private Icon|CustomIcon|Absent $icon = Absent::Property;

    private true|Absent $aside = Absent::Property;

    private true|Absent $compact = Absent::Property;

    private true|Absent $secondary = Absent::Property;

    private true|Absent $collapsible = Absent::Property;

    private true|Absent $collapsed = Absent::Property;

    private true|Absent $persistCollapsed = Absent::Property;

    private false|Absent $grow = Absent::Property;

    private bool $isLazy = false;

    private ?string $key = null;

    /** @var list<Item|class-string<FormAction<*, *>|Action<*, *>>> */
    private array $headerActions = [];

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

    /** Loads its entries once it scrolls into view. An infolist's section alone takes it. */
    public function lazy(): self
    {
        $this->isLazy = true;
        $this->shown->loadWith($this->resolvedKey());

        return $this;
    }

    /** What the page asks for a lazy section by. Its heading in kebab case unless set, so set one where the heading follows the user's language. */
    public function key(string $key): self
    {
        $this->key = $key;

        return $this->isLazy ? $this->lazy() : $this;
    }

    private function resolvedKey(): string
    {
        return $this->key ?? (new Name($this->heading))->id();
    }

    /** Keeps it as wide as its content in a Flex, beside what takes the rest. */
    public function withoutGrow(): self
    {
        $this->grow = false;

        return $this;
    }

    /** @param list<Item|class-string<FormAction<*, *>|Action<*, *>>> $actions Beside the heading. An infolist's section takes the resource's record actions. */
    public function headerActions(array $actions): self
    {
        $this->headerActions = $actions;

        return $this;
    }

    /** @param list<Item|class-string<FormAction<*, *>>> $actions Under the fields, such as `SaveSectionAction::make()`. */
    public function footerActions(array $actions): self
    {
        $this->footerActions = $actions;

        return $this;
    }

    /** @internal */
    public function actions(): array
    {
        return [...$this->headerActions, ...$this->footerActions];
    }

    /** @internal */
    public function recordActions(): array
    {
        return $this->headerActions;
    }

    /** @internal */
    public function misuses(): array
    {
        return array_any($this->headerActions, fn (Item|string $action): bool => $action instanceof SaveSectionAction)
            ? ["the section [{$this->heading}] saves itself from its header: move SaveSectionAction to its footer."]
            : [];
    }

    /** @internal */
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
            headerActions: $form->headerActions($this->headerActions),
            icon: $this->icon,
            inlineLabel: $this->inlineLabel,
            lazy: $this->isLazy ? $this->resolvedKey() : Absent::Property,
            persistCollapsed: $this->persistCollapsed,
            secondary: $this->secondary,
        );
    }
}
