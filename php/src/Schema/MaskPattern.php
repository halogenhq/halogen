<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class MaskPattern extends WireObject implements Mask
{
    public function __construct(public string $pattern) {}
}
