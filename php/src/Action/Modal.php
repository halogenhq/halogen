<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;

/** How the modal that an action opens before it runs shows. */
abstract class Modal extends Trigger
{
    public private(set) ?string $modalHeading = null;

    public private(set) ?string $modalDescription = null;

    public private(set) ?string $modalSubmitActionLabel = null;

    public private(set) Icon|CustomIcon|null $modalIcon = null;

    public private(set) Color|CustomColor|null $modalIconColor = null;

    public private(set) ?Width $modalWidth = null;

    public private(set) bool $isSlideOver = false;

    public private(set) bool $isClosedByClickingAway = true;

    public function modalHeading(string $heading): static
    {
        $this->modalHeading = $heading;

        return $this;
    }

    public function modalDescription(string $description): static
    {
        $this->modalDescription = $description;

        return $this;
    }

    public function modalSubmitActionLabel(string $label): static
    {
        $this->modalSubmitActionLabel = $label;

        return $this;
    }

    public function modalIcon(Icon|CustomIcon $icon): static
    {
        $this->modalIcon = $icon;

        return $this;
    }

    public function modalIconColor(Color|CustomColor $color): static
    {
        $this->modalIconColor = $color;

        return $this;
    }

    public function modalWidth(Width $width): static
    {
        $this->modalWidth = $width;

        return $this;
    }

    /** Opens the modal as a panel from the page's side. */
    public function slideOver(): static
    {
        $this->isSlideOver = true;

        return $this;
    }

    public function withoutClosingByClickingAway(): static
    {
        $this->isClosedByClickingAway = false;

        return $this;
    }
}
