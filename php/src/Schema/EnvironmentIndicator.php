<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class EnvironmentIndicator extends WireObject
{
    public function __construct(
        public Color|CustomColor $color,
        public string $label,
    ) {}
}
