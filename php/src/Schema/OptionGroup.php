<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OptionGroup extends WireObject
{
    /** @param  list<SelectOption>  $options */
    public function __construct(
        public string $label,
        public array $options,
    ) {}
}
