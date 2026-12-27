<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SaveButton extends WireObject
{
    protected const array SPREADS = ['visibility'];

    /** @param Map<mixed> $values */
    public function __construct(
        public string $label,
        public string $name,
        public Map $values,
        public Visibility $visibility = new Visibility,
    ) {}
}
