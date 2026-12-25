<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ProgressThreshold extends WireObject
{
    public function __construct(
        public Color|CustomColor $color,
        public int $from,
    ) {}
}
