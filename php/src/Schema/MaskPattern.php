<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class MaskPattern extends WireObject implements Mask
{
    public function __construct(public string $pattern) {}
}
