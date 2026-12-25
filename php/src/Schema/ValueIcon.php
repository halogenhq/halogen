<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ValueIcon extends WireObject
{
    public function __construct(
        public CustomIcon|Icon $icon,
        public mixed $value,
    ) {}
}
