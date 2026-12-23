<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Schema\ActionSize;
use Halogen\Schema\ActionView;
use Halogen\Schema\Color;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\IconPosition;
use Halogen\Schema\NavigationBadge;

/** How the trigger of an action, or of a group of them, shows. */
abstract class Trigger
{
    public private(set) ?string $label = null;

    public private(set) Icon|CustomIcon|null $icon = null;

    public private(set) Color|CustomColor|null $color = null;

    public private(set) ?ActionView $view = null;

    public private(set) ?string $tooltip = null;

    public private(set) bool $isOutlined = false;

    public private(set) ?ActionSize $size = null;

    public private(set) ?IconPosition $iconPosition = null;

    public private(set) ?ContainerSize $labeledFrom = null;

    public private(set) ?NavigationBadge $countBadge = null;

    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): static
    {
        $this->icon = $icon;

        return $this;
    }

    public function color(Color|CustomColor $color): static
    {
        $this->color = $color;

        return $this;
    }

    public function button(): static
    {
        $this->view = ActionView::Button;

        return $this;
    }

    public function link(): static
    {
        $this->view = ActionView::Link;

        return $this;
    }

    /** Shows the icon alone. The label is its accessible name. */
    public function iconButton(): static
    {
        $this->view = ActionView::IconButton;

        return $this;
    }

    /** Shows the trigger as a badge. A count on its corner is `countBadge()`. */
    public function badge(): static
    {
        $this->view = ActionView::Badge;

        return $this;
    }

    public function tooltip(string $tooltip): static
    {
        $this->tooltip = $tooltip;

        return $this;
    }

    public function outlined(): static
    {
        $this->isOutlined = true;

        return $this;
    }

    public function size(ActionSize $size): static
    {
        $this->size = $size;

        return $this;
    }

    public function iconPosition(IconPosition $position): static
    {
        $this->iconPosition = $position;

        return $this;
    }

    /** Shows the icon alone where the container is narrower. */
    public function labeledFrom(ContainerSize $size): static
    {
        $this->labeledFrom = $size;

        return $this;
    }

    public function countBadge(NavigationBadge $badge): static
    {
        $this->countBadge = $badge;

        return $this;
    }
}
