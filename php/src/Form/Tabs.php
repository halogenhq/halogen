<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Tabs as Schema;

/** Shows one tab of fields at a time. A save sends the fields of each, and a tab with an error says so. */
final class Tabs extends Layout
{
    use LocksFields, TakesInlineLabel, TakesPlace;

    private int $activeTab = 1;

    private true|Absent $vertical = Absent::Property;

    private false|Absent $contained = Absent::Property;

    private true|Absent $persistTab = Absent::Property;

    /** @param list<Tab> $tabs */
    private function __construct(private readonly array $tabs) {}

    /** @param list<Tab> $tabs */
    public static function make(array $tabs): self
    {
        return new self($tabs);
    }

    /** The tab that opens first, by its position from 1. */
    public function activeTab(int $position): self
    {
        $this->activeTab = $position;

        return $this;
    }

    /** Lists the tabs down the side. */
    public function vertical(): self
    {
        $this->vertical = true;

        return $this;
    }

    /** Draws no card around the tabs. */
    public function withoutContainer(): self
    {
        $this->contained = false;

        return $this;
    }

    /** Opens the tab that the user last opened in their browser. */
    public function persistTab(): self
    {
        $this->persistTab = true;

        return $this;
    }

    /** @internal */
    public function components(): array
    {
        return $this->tabs;
    }

    /** @internal */
    public function misuses(): array
    {
        return Position::problems('Tabs', 'tab', array_map(fn (Tab $tab): string => $tab->resolvedKey(), $this->tabs), $this->activeTab, 'activeTab()');
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            children: $children,
            visibility: $this->shown->toSchema(),
            activeTab: $this->activeTab === 1 ? Absent::Property : ($this->tabs[$this->activeTab - 1] ?? null)?->resolvedKey() ?? Absent::Property,
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            contained: $this->contained,
            inlineLabel: $this->inlineLabel,
            persistTab: $this->persistTab,
            vertical: $this->vertical,
        );
    }
}
