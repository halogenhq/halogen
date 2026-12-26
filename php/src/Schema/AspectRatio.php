<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AspectRatio extends WireObject
{
    public function __construct(
        public int $height,
        public int $width,
    ) {}
}
