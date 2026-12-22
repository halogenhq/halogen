<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class OptionGroup extends WireObject
{
    /** @param  list<SelectOption>  $options */
    public function __construct(
        public string $label,
        public array $options,
    ) {}
}
