<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Halogen\I18n\Words;
use Halogen\Icons\IconDrawings;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationGroup as Schema;
use Halogen\Schema\NavigationItem as ItemSchema;
use Halogen\Support\EnumLabels;
use UnitEnum;

/** A group of the sidebar. An item joins it by its label, which the `lang` files may translate, or by a case of an enum. */
final class NavigationGroup
{
    private Icon|CustomIcon|null $icon = null;

    private bool $isCollapsible = false;

    private bool $isCollapsed = false;

    private function __construct(private readonly UnitEnum|string $group) {}

    public static function make(UnitEnum|string $group): self
    {
        return new self($group);
    }

    /** What stands for the group while the sidebar is collapsed to its icons. */
    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    public function collapsible(): self
    {
        $this->isCollapsible = true;

        return $this;
    }

    /** Folds the group away until the user opens it. */
    public function collapsed(): self
    {
        $this->isCollapsible = $this->isCollapsed = true;

        return $this;
    }

    /** @internal */
    public function label(): string
    {
        return self::labelOf($this->group);
    }

    /** @internal */
    public static function labelOf(UnitEnum|string $group): string
    {
        return is_string($group) ? Words::text($group) : EnumLabels::label($group);
    }

    /**
     * @internal
     *
     * @param  list<ItemSchema>  $items
     */
    public function toSchema(array $items): Schema
    {
        return new Schema(
            items: $items,
            collapsed: $this->isCollapsed ?: Absent::Property,
            collapsible: $this->isCollapsible ?: Absent::Property,
            icon: $this->icon ?? Absent::Property,
            iconNodes: IconDrawings::in($this->icon, $items) ?? Absent::Property,
            label: $this->label(),
        );
    }
}
