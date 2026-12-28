<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;

/** @internal */
trait TakesCards
{
    private bool $isCards = false;

    private bool $isWithoutEnumIcons = false;

    /** @var array<Icon|CustomIcon> */
    private array $icons = [];

    /** Draws each option as a card, with its icon, its label and its description. An enum's cases bring their icons. */
    public function cards(): static
    {
        $this->isCards = true;

        return $this;
    }

    /** @param array<Icon|CustomIcon> $icons By the option's value, on the `cards()`. */
    public function icons(array $icons): static
    {
        $this->icons = array_replace($this->icons, $icons);

        return $this;
    }

    /** Leaves out the icons that the enum gives its cases. */
    public function withoutIcons(): static
    {
        $this->isWithoutEnumIcons = true;

        return $this;
    }

    /** @return array<Icon|CustomIcon> */
    private function cardIcons(): array
    {
        return $this->isCards ? array_replace($this->isWithoutEnumIcons ? [] : $this->enumIcons(), $this->icons) : [];
    }

    /** @return list<string> */
    private function cardProblems(): array
    {
        return ! $this->isCards && $this->icons !== [] ? ['has `icons()`, which only cards show: call `cards()`.'] : [];
    }
}
