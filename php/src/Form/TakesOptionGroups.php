<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\OptionGroup;

/** @internal */
trait TakesOptionGroups
{
    /** @var array<string, array<string>> */
    private array $optionGroups = [];

    /** @param array<string, array<string>> $groups The labels by value, by the heading that they stand under. */
    public function optionGroups(array $groups): static
    {
        $this->optionGroups = array_replace($this->optionGroups, $groups);

        return $this;
    }

    /** @return array<string> */
    private function grouped(): array
    {
        return array_replace($this->options ?? [], ...array_values($this->optionGroups));
    }

    /** @return list<OptionGroup>|Absent */
    private function shownGroups(): array|Absent
    {
        return $this->optionGroups === [] ? Absent::Property : array_map(
            fn (string $label, array $options): OptionGroup => new OptionGroup($label, $this->optionsOf($options)),
            array_keys($this->optionGroups),
            array_values($this->optionGroups),
        );
    }
}
