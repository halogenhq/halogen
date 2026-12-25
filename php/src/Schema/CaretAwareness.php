<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CaretAwareness extends WireObject
{
    public function __construct(public string $update) {}
}
