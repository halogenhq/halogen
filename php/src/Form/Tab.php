<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\Relation;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Tab as Schema;

/** One of a form's {@see Tabs}. */
final class Tab extends Layout
{
    use HoldsComponents, LocksFields, TakesKey, TakesLayoutColumns;

    private Icon|CustomIcon|Absent $icon = Absent::Property;

    private string|Absent $badge = Absent::Property;

    private Color|CustomColor|Absent $badgeColor = Absent::Property;

    private string|Absent $badgeCount = Absent::Property;

    private function __construct(public readonly string $label) {}

    public static function make(string $label): self
    {
        return new self($label);
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /** A short text after the label. */
    public function badge(string $badge): self
    {
        $this->badge = $badge;

        return $this;
    }

    public function badgeColor(Color|CustomColor $color): self
    {
        $this->badgeColor = $color;

        return $this;
    }

    /**
     * Shows how many records the relation's field holds, as the user picks them.
     *
     * @param  Relation<*>  $relation
     */
    public function badgeCount(Relation $relation): self
    {
        $this->badgeCount = $relation->name();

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
            badge: $this->badge,
            badgeColor: $this->badgeColor,
            badgeCount: $this->badgeCount,
            columns: $this->columns ?? Absent::Property,
            icon: $this->icon,
        );
    }
}
